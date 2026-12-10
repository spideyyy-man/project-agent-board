import express, { NextFunction, Request, Response } from 'express';
import cors from 'cors';
import { config } from './config';
import { connectDatabase, ensureIndexes, syncDatabase } from './db';
import './db/models';
import apiRoutes from './routes';

const app = express();

app.use(cors());
app.use(express.json({ limit: '2mb' }));

app.get('/health', (_req, res) => {
  res.json({ status: 'ok', timestamp: new Date() });
});

app.use('/api', apiRoutes);

app.use('/api', (_req, res) => {
  res.status(404).json({ success: false, error: 'Not found' });
});

app.use((error: Error, _req: Request, res: Response, _next: NextFunction) => {
  console.error('Unhandled error:', error);
  if (res.headersSent) return;
  res.status(500).json({ success: false, error: 'Internal server error' });
});

async function start(): Promise<void> {
  try {
    await connectDatabase();
    await syncDatabase(false);
    await ensureIndexes();
    app.listen(config.port, () => {
      console.log(`Command Center API running on http://localhost:${config.port}`);
    });
  } catch (error) {
    console.error('Failed to start server:', error);
    process.exit(1);
  }
}

start();
