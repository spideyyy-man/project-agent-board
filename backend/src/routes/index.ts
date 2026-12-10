import { Router } from 'express';
import projectsRouter from './projects';
import toolsRouter from './tools';
import sessionsRouter from './sessions';
import overviewRouter from './overview';

const router = Router();

router.use('/projects', projectsRouter);
router.use('/tools', toolsRouter);
router.use('/sessions', sessionsRouter);
router.use('/overview', overviewRouter);

export default router;
