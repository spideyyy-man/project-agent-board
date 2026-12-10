import { Router, Request, Response } from 'express';
import { randomUUID } from 'crypto';
import { z } from 'zod';
import { AIToolModel } from '../db/models';
import { HttpError, sendError } from '../utils/http';
import { toToolDTO } from '../services/serialize';

const router = Router();

const toolFields = z.object({
  name: z.string().trim().min(1, 'Tool name is required').max(80),
  provider: z.string().max(80).default(''),
  icon: z.string().max(16).default('✦'),
  category: z.string().max(40).default('Other'),
  description: z.string().max(2000).default(''),
});

const updateToolSchema = toolFields.partial();

router.get('/', async (_req: Request, res: Response) => {
  try {
    const tools = await AIToolModel.findAll({ order: [['name', 'ASC']] });
    res.json({ success: true, data: tools.map(toToolDTO) });
  } catch (error) {
    sendError(res, error, 'Failed to fetch AI tools');
  }
});

router.post('/', async (req: Request, res: Response) => {
  try {
    const data = toolFields.parse(req.body);
    const tool = await AIToolModel.create({ id: randomUUID(), ...data });
    res.status(201).json({ success: true, data: toToolDTO(tool) });
  } catch (error) {
    sendError(res, error, 'Failed to create AI tool');
  }
});

router.put('/:id', async (req: Request, res: Response) => {
  try {
    const tool = await AIToolModel.findByPk(req.params.id);
    if (!tool) throw new HttpError(404, 'AI tool not found');
    const data = updateToolSchema.parse(req.body);
    await tool.update(data);
    res.json({ success: true, data: toToolDTO(tool) });
  } catch (error) {
    sendError(res, error, 'Failed to update AI tool');
  }
});

router.delete('/:id', async (req: Request, res: Response) => {
  try {
    const tool = await AIToolModel.findByPk(req.params.id);
    if (!tool) throw new HttpError(404, 'AI tool not found');
    await tool.destroy();
    res.status(204).send();
  } catch (error) {
    sendError(res, error, 'Failed to delete AI tool');
  }
});

export default router;
