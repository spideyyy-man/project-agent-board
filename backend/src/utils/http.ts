import { Response } from 'express';
import { z } from 'zod';

export class HttpError extends Error {
  constructor(
    public status: number,
    message: string,
    public code?: string
  ) {
    super(message);
    this.name = 'HttpError';
  }
}

export function sendError(res: Response, error: unknown, fallback: string): void {
  if (error instanceof z.ZodError) {
    const message = error.errors
      .map((issue) => (issue.path.length ? `${issue.path.join('.')}: ${issue.message}` : issue.message))
      .join('; ');
    res.status(400).json({ success: false, error: message });
    return;
  }
  if (error instanceof HttpError) {
    res.status(error.status).json({ success: false, error: error.message, code: error.code });
    return;
  }
  console.error(fallback, error);
  res.status(500).json({ success: false, error: fallback });
}
