import { Router, Request, Response } from 'express';
import { fn, col } from 'sequelize';
import { ProjectModel, WorkSessionModel } from '../db/models';
import { ProjectStatus, SessionStatus } from '../types';
import { sendError } from '../utils/http';
import { loadProjectDTOs, loadSessionDTO, loadSessionDTOs } from '../services/serialize';

const router = Router();

router.get('/', async (_req: Request, res: Response) => {
  try {
    const statusCounts = (await ProjectModel.findAll({
      attributes: ['status', [fn('COUNT', col('id')), 'count']],
      group: ['status'],
      raw: true,
    })) as unknown as Array<{ status: string; count: string }>;

    const stats: Record<string, number> = {
      total: 0,
      planned: 0,
      active: 0,
      paused: 0,
      completed: 0,
      archived: 0,
    };
    for (const row of statusCounts) {
      const count = Number.parseInt(row.count, 10) || 0;
      stats[row.status] = count;
      stats.total += count;
    }

    const activeSessionModel = await WorkSessionModel.findOne({
      where: { status: SessionStatus.ACTIVE },
    });

    const resumeProjects = await loadProjectDTOs({
      where: { status: ProjectStatus.PAUSED },
      order: [[fn('COALESCE', col('lastWorkedAt'), col('updatedAt'), col('createdAt')), 'DESC']],
      limit: 6,
    });

    const recentModels = await WorkSessionModel.findAll({
      where: { status: SessionStatus.COMPLETED },
      order: [['startedAt', 'DESC']],
      limit: 5,
    });

    res.json({
      success: true,
      data: {
        stats,
        activeSession: activeSessionModel ? await loadSessionDTO(activeSessionModel) : null,
        resumeProjects,
        recentSessions: await loadSessionDTOs(recentModels),
      },
    });
  } catch (error) {
    sendError(res, error, 'Failed to load overview');
  }
});

export default router;
