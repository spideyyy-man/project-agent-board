import { Router, Request, Response } from 'express';
import { randomUUID } from 'crypto';
import { z } from 'zod';
import { UniqueConstraintError } from 'sequelize';
import {
  AIToolModel,
  ProjectModel,
  ProjectAIToolModel,
  SessionProjectAIToolModel,
  SessionProjectModel,
  WorkSessionModel,
} from '../db/models';
import { sequelize } from '../db';
import { EndProjectStatus, ProjectStatus, SessionStatus } from '../types';
import { HttpError, sendError } from '../utils/http';
import { loadSessionDTO, loadSessionDTOs } from '../services/serialize';

const router = Router();

const startSessionSchema = z.object({
  notes: z.string().max(50000).default(''),
  projects: z
    .array(
      z.object({
        projectId: z.string().uuid(),
        toolIds: z.array(z.string().uuid()).optional(),
      })
    )
    .min(1, 'Select at least one project to start a session'),
});

const endSessionSchema = z.object({
  notes: z.string().max(50000).optional(),
  projects: z
    .array(
      z.object({
        sessionProjectId: z.string().uuid(),
        status: z.nativeEnum(EndProjectStatus),
      })
    )
    .default([]),
});

const ACTIVE_SESSION_MESSAGE = 'You already have an active session. End it before starting a new one.';

const endStatusToProjectStatus: Record<EndProjectStatus, ProjectStatus> = {
  [EndProjectStatus.ACTIVE]: ProjectStatus.ACTIVE,
  [EndProjectStatus.PAUSED]: ProjectStatus.PAUSED,
  [EndProjectStatus.COMPLETED]: ProjectStatus.COMPLETED,
};

router.get('/', async (req: Request, res: Response) => {
  try {
    const { status, projectId } = req.query;
    const limitRaw = Number.parseInt(String(req.query.limit ?? '50'), 10);
    const limit = Number.isFinite(limitRaw) ? Math.min(Math.max(limitRaw, 1), 200) : 50;

    const where: Record<string, unknown> = {};
    if (status === SessionStatus.ACTIVE || status === SessionStatus.COMPLETED) {
      where.status = status;
    }
    if (typeof projectId === 'string' && projectId) {
      const links = await SessionProjectModel.findAll({ where: { projectId }, attributes: ['sessionId'] });
      where.id = links.map((link) => link.sessionId);
    }

    const sessions = await WorkSessionModel.findAll({
      where,
      order: [['startedAt', 'DESC']],
      limit,
    });
    const dtos = await loadSessionDTOs(sessions);
    res.json({ success: true, data: dtos });
  } catch (error) {
    sendError(res, error, 'Failed to fetch sessions');
  }
});

router.get('/active', async (_req: Request, res: Response) => {
  try {
    const session = await WorkSessionModel.findOne({ where: { status: SessionStatus.ACTIVE } });
    if (!session) {
      res.json({ success: true, data: null });
      return;
    }
    res.json({ success: true, data: await loadSessionDTO(session) });
  } catch (error) {
    sendError(res, error, 'Failed to fetch active session');
  }
});

router.get('/:id', async (req: Request, res: Response) => {
  try {
    const session = await WorkSessionModel.findByPk(req.params.id);
    if (!session) throw new HttpError(404, 'Session not found');
    res.json({ success: true, data: await loadSessionDTO(session) });
  } catch (error) {
    sendError(res, error, 'Failed to fetch session');
  }
});

router.post('/', async (req: Request, res: Response) => {
  try {
    const data = startSessionSchema.parse(req.body);

    const existingActive = await WorkSessionModel.findOne({ where: { status: SessionStatus.ACTIVE } });
    if (existingActive) throw new HttpError(409, ACTIVE_SESSION_MESSAGE, 'ACTIVE_SESSION_EXISTS');

    const projectIds = [...new Set(data.projects.map((project) => project.projectId))];
    if (projectIds.length !== data.projects.length) {
      throw new HttpError(400, 'A project can only appear once in a session');
    }

    const projects = await ProjectModel.findAll({ where: { id: projectIds } });
    if (projects.length !== projectIds.length) {
      throw new HttpError(400, 'One or more projects were not found');
    }
    const archived = projects.filter((project) => project.status === ProjectStatus.ARCHIVED);
    if (archived.length > 0) {
      throw new HttpError(400, `Archived projects cannot be added: ${archived.map((p) => p.name).join(', ')}`);
    }

    const allToolIds = [
      ...new Set(
        data.projects
          .flatMap((project) => project.toolIds ?? [])
          .filter((id): id is string => typeof id === 'string' && id.length > 0)
      ),
    ];
    // Load permanent project AI tool assignments before building tool map
    const permLinks = await ProjectAIToolModel.findAll({
      where: { projectId: projectIds },
      include: [{ model: AIToolModel, as: 'tool' }],
      order: [['createdAt', 'ASC']],
    });
    const permanentToolMap = new Map<string, string[]>();
    for (const link of permLinks) {
      const pid = link.projectId;
      const tid = link.tool?.id;
      if (pid && tid) {
        if (!permanentToolMap.has(pid)) permanentToolMap.set(pid, []);
        permanentToolMap.get(pid)!.push(tid);
      }
    }
    const allPermToolIds = [...new Set([...allToolIds, ...[...permanentToolMap.values()].flat()])];
    const tools = allPermToolIds.length ? await AIToolModel.findAll({ where: { id: allPermToolIds } }) : [];
    const toolById = new Map(tools.map((tool) => [tool.id, tool]));
    const missingToolIds = allPermToolIds.filter((toolId) => !toolById.has(toolId));
    if (missingToolIds.length > 0) {
      throw new HttpError(400, 'One or more selected AI tools no longer exist');
    }

    const projectById = new Map(projects.map((project) => [project.id, project]));
    const now = new Date();

    const session = await sequelize.transaction(async (transaction) => {
      const created = await WorkSessionModel.create(
        {
          id: randomUUID(),
          startedAt: now,
          status: SessionStatus.ACTIVE,
          notes: data.notes,
        },
        { transaction }
      );

      for (let index = 0; index < data.projects.length; index += 1) {
        const entry = data.projects[index];
        const project = projectById.get(entry.projectId)!;
        // Determine toolIds: use provided toolIds, fall back to permanent project defaults
        const toolIds = entry.toolIds !== undefined
          ? [...new Set(entry.toolIds)]
          : [...new Set((permanentToolMap.get(entry.projectId) ?? []))];
        const sessionProject = await SessionProjectModel.create(
          {
            id: randomUUID(),
            sessionId: created.id,
            projectId: project.id,
            projectNameSnapshot: project.name,
            projectIconSnapshot: project.icon,
            position: index,
            addedAt: now,
          },
          { transaction }
        );

        for (const toolId of [...new Set(toolIds)]) {
          const tool = toolById.get(toolId)!;
          await SessionProjectAIToolModel.create(
            {
              id: randomUUID(),
              sessionProjectId: sessionProject.id,
              aiToolId: tool.id,
              toolNameSnapshot: tool.name,
              toolProviderSnapshot: tool.provider,
              toolIconSnapshot: tool.icon,
            },
            { transaction }
          );
        }
      }

      await ProjectModel.update(
        { status: ProjectStatus.ACTIVE, lastWorkedAt: now },
        { where: { id: projectIds }, transaction }
      );

      return created;
    });

    res.status(201).json({ success: true, data: await loadSessionDTO(session) });
  } catch (error) {
    if (error instanceof UniqueConstraintError) {
      sendError(res, new HttpError(409, ACTIVE_SESSION_MESSAGE, 'ACTIVE_SESSION_EXISTS'), 'Failed to start session');
      return;
    }
    sendError(res, error, 'Failed to start session');
  }
});

router.post('/:id/end', async (req: Request, res: Response) => {
  try {
    const session = await WorkSessionModel.findByPk(req.params.id, {
      include: [{ model: SessionProjectModel, as: 'sessionProjects' }],
    });
    if (!session) throw new HttpError(404, 'Session not found');
    if (session.status !== SessionStatus.ACTIVE) {
      throw new HttpError(409, 'This session has already ended.');
    }

    const data = endSessionSchema.parse(req.body);
    const sessionProjects = session.sessionProjects ?? [];
    const sessionProjectById = new Map(sessionProjects.map((sp) => [sp.id, sp]));
    for (const entry of data.projects) {
      if (!sessionProjectById.has(entry.sessionProjectId)) {
        throw new HttpError(400, 'A session project does not belong to this session');
      }
    }
    const statusById = new Map(data.projects.map((entry) => [entry.sessionProjectId, entry.status]));
    const endedAt = new Date();

    await sequelize.transaction(async (transaction) => {
      await session.update(
        {
          endedAt,
          status: SessionStatus.COMPLETED,
          notes: data.notes !== undefined ? data.notes : session.notes,
        },
        { transaction }
      );

      for (const sessionProject of sessionProjects) {
        const nextStatus = statusById.get(sessionProject.id) ?? EndProjectStatus.ACTIVE;
        await sessionProject.update({ statusAtEnd: nextStatus }, { transaction });
        if (sessionProject.projectId) {
          await ProjectModel.update(
            { status: endStatusToProjectStatus[nextStatus], lastWorkedAt: endedAt },
            { where: { id: sessionProject.projectId }, transaction }
          );
        }
      }
    });

    res.json({ success: true, data: await loadSessionDTO(session) });
  } catch (error) {
    sendError(res, error, 'Failed to end session');
  }
});

export default router;
