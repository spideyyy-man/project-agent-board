import { Router, Request, Response } from 'express';
import { randomUUID } from 'crypto';
import { z } from 'zod';
import {
  AIToolModel,
  ProjectAIToolModel,
  ProjectModel,
  SessionProjectAIToolModel,
  SessionProjectModel,
  WorkSessionModel,
} from '../db/models';
import { sequelize } from '../db';
import { ProjectStatus } from '../types';
import { HttpError, sendError } from '../utils/http';
import { loadProjectDTO, loadProjectDTOs } from '../services/serialize';

const router = Router();

const statusSchema = z.nativeEnum(ProjectStatus);

const projectFields = z.object({
  name: z.string().trim().min(1, 'Project name is required').max(120),
  description: z.string().max(5000).default(''),
  icon: z.string().max(16).default('▦'),
  category: z.string().max(60).default(''),
  directory: z
    .string()
    .max(1000)
    .nullish()
    .transform((value) => value ?? ''),
  status: statusSchema.default(ProjectStatus.PLANNED),
  notes: z.string().max(50000).default(''),
});

const createProjectSchema = projectFields.extend({
  toolIds: z.array(z.string().uuid()).default([]),
});

const updateProjectSchema = projectFields.partial().extend({
  toolIds: z.array(z.string().uuid()).optional(),
});

const setToolsSchema = z.object({
  toolIds: z.array(z.string().uuid()).default([]),
});

async function replaceProjectTools(projectId: string, toolIds: string[]): Promise<void> {
  const unique = [...new Set(toolIds)];
  if (unique.length > 0) {
    const found = await AIToolModel.count({ where: { id: unique } });
    if (found !== unique.length) {
      throw new HttpError(400, 'One or more AI tools were not found');
    }
  }
  await sequelize.transaction(async (transaction) => {
    await ProjectAIToolModel.destroy({ where: { projectId }, transaction });
    if (unique.length > 0) {
      await ProjectAIToolModel.bulkCreate(
        unique.map((aiToolId) => ({ id: randomUUID(), projectId, aiToolId })),
        { transaction }
      );
    }
  });
}

router.get('/', async (_req: Request, res: Response) => {
  try {
    const projects = await loadProjectDTOs();
    res.json({ success: true, data: projects });
  } catch (error) {
    sendError(res, error, 'Failed to fetch projects');
  }
});

router.get('/:id', async (req: Request, res: Response) => {
  try {
    const project = await ProjectModel.findByPk(req.params.id);
    if (!project) throw new HttpError(404, 'Project not found');

    const dto = await loadProjectDTO(project);

    const sessionLinks = await SessionProjectModel.findAll({
      where: { projectId: project.id },
      include: [
        { model: WorkSessionModel, as: 'session' },
        { model: SessionProjectAIToolModel, as: 'sessionTools' },
      ],
    });

    const sessions = [];
    for (const link of sessionLinks) {
      const session = link.session;
      if (!session) continue;
      sessions.push({
        sessionId: session.id,
        startedAt: session.startedAt.toISOString(),
        endedAt: session.endedAt ? session.endedAt.toISOString() : null,
        status: session.status,
        notes: session.notes,
        statusAtEnd: link.statusAtEnd ?? null,
        tools: (link.sessionTools ?? []).map((tool) => ({
          id: tool.id,
          name: tool.toolNameSnapshot,
          provider: tool.toolProviderSnapshot,
          icon: tool.toolIconSnapshot ?? null,
        })),
      });
    }
    sessions.sort((a, b) => new Date(b.startedAt).getTime() - new Date(a.startedAt).getTime());

    res.json({ success: true, data: { ...dto, sessions } });
  } catch (error) {
    sendError(res, error, 'Failed to fetch project');
  }
});

router.post('/', async (req: Request, res: Response) => {
  try {
    const data = createProjectSchema.parse(req.body);
    const project = await sequelize.transaction(async (transaction) => {
      const created = await ProjectModel.create(
        {
          id: randomUUID(),
          name: data.name,
          description: data.description,
          icon: data.icon,
          category: data.category,
          directory: data.directory || null,
          status: data.status,
          notes: data.notes,
        },
        { transaction }
      );
      const unique = [...new Set(data.toolIds)];
      if (unique.length > 0) {
        const found = await AIToolModel.count({ where: { id: unique }, transaction });
        if (found !== unique.length) throw new HttpError(400, 'One or more AI tools were not found');
        await ProjectAIToolModel.bulkCreate(
          unique.map((aiToolId) => ({ id: randomUUID(), projectId: created.id, aiToolId })),
          { transaction }
        );
      }
      return created;
    });
    const dto = await loadProjectDTO(project);
    res.status(201).json({ success: true, data: dto });
  } catch (error) {
    sendError(res, error, 'Failed to create project');
  }
});

router.put('/:id', async (req: Request, res: Response) => {
  try {
    const project = await ProjectModel.findByPk(req.params.id);
    if (!project) throw new HttpError(404, 'Project not found');

    const data = updateProjectSchema.parse(req.body);
    const updates: Record<string, unknown> = {};
    if (data.name !== undefined) updates.name = data.name;
    if (data.description !== undefined) updates.description = data.description;
    if (data.icon !== undefined) updates.icon = data.icon;
    if (data.category !== undefined) updates.category = data.category;
    if (data.directory !== undefined) updates.directory = data.directory || null;
    if (data.status !== undefined) updates.status = data.status;
    if (data.notes !== undefined) updates.notes = data.notes;

    if (Object.keys(updates).length > 0) {
      await project.update(updates);
    }
    if (data.toolIds !== undefined) {
      await replaceProjectTools(project.id, data.toolIds);
    }

    const dto = await loadProjectDTO(project);
    res.json({ success: true, data: dto });
  } catch (error) {
    sendError(res, error, 'Failed to update project');
  }
});

router.put('/:id/tools', async (req: Request, res: Response) => {
  try {
    const project = await ProjectModel.findByPk(req.params.id);
    if (!project) throw new HttpError(404, 'Project not found');
    const data = setToolsSchema.parse(req.body);
    await replaceProjectTools(project.id, data.toolIds);
    const dto = await loadProjectDTO(project);
    res.json({ success: true, data: dto });
  } catch (error) {
    sendError(res, error, 'Failed to update project tools');
  }
});

router.delete('/:id', async (req: Request, res: Response) => {
  try {
    const project = await ProjectModel.findByPk(req.params.id);
    if (!project) throw new HttpError(404, 'Project not found');

    const historyCount = await SessionProjectModel.count({ where: { projectId: project.id } });
    if (historyCount > 0) {
      throw new HttpError(
        409,
        `This project appears in ${historyCount} session${historyCount === 1 ? '' : 's'}. Archive it instead to keep your history intact.`
      );
    }

    await project.destroy();
    res.status(204).send();
  } catch (error) {
    sendError(res, error, 'Failed to delete project');
  }
});

router.get('/:id/stats', async (req: Request, res: Response) => {
  try {
    const project = await ProjectModel.findByPk(req.params.id);
    if (!project) throw new HttpError(404, 'Project not found');
    const [sessions, tools] = await Promise.all([
      SessionProjectModel.count({ where: { projectId: project.id } }),
      ProjectAIToolModel.count({ where: { projectId: project.id } }),
    ]);
    res.json({ success: true, data: { sessions, tools } });
  } catch (error) {
    sendError(res, error, 'Failed to fetch project stats');
  }
});

export default router;
