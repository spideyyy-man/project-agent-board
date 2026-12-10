import type {
  AITool,
  ApiResponse,
  OverviewData,
  Project,
  ProjectDetailData,
  ProjectStatus,
  SessionStatus,
  WorkSession,
} from '../types';

const API_BASE = '/api';

export class ApiError extends Error {
  status: number;
  code?: string;

  constructor(message: string, status: number, code?: string) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
    this.code = code;
  }
}

async function request<T>(path: string, options?: RequestInit): Promise<T> {
  const response = await fetch(`${API_BASE}${path}`, {
    headers: { 'Content-Type': 'application/json' },
    ...options,
  });
  if (response.status === 204) {
    return undefined as T;
  }
  let payload: ApiResponse<T> | null = null;
  try {
    payload = (await response.json()) as ApiResponse<T>;
  } catch {
    payload = null;
  }
  if (!response.ok || !payload || !payload.success) {
    throw new ApiError(
      payload?.error || `Request failed (${response.status})`,
      response.status,
      payload?.code
    );
  }
  return payload.data as T;
}

export interface ProjectInput {
  name: string;
  description?: string;
  icon?: string;
  category?: string;
  directory?: string | null;
  notes?: string;
  status?: ProjectStatus;
}

export interface ToolInput {
  name: string;
  provider?: string;
  icon?: string;
  category?: string;
  description?: string;
}

export interface StartSessionInput {
  notes?: string;
  projects: { projectId: string; toolIds: string[] }[];
}

export interface EndSessionInput {
  notes?: string;
  projects: { sessionProjectId: string; status: 'active' | 'paused' | 'completed' }[];
}

export const api = {
  overview: {
    get: () => request<OverviewData>('/overview'),
  },
  projects: {
    list: () => request<Project[]>('/projects'),
    get: (id: string) => request<ProjectDetailData>(`/projects/${id}`),
    create: (data: ProjectInput) =>
      request<Project>('/projects', { method: 'POST', body: JSON.stringify(data) }),
    update: (id: string, data: Partial<ProjectInput>) =>
      request<Project>(`/projects/${id}`, { method: 'PUT', body: JSON.stringify(data) }),
    setTools: (id: string, toolIds: string[]) =>
      request<Project>(`/projects/${id}/tools`, {
        method: 'PUT',
        body: JSON.stringify({ toolIds }),
      }),
    delete: (id: string) => request<void>(`/projects/${id}`, { method: 'DELETE' }),
  },
  tools: {
    list: () => request<AITool[]>('/tools'),
    create: (data: ToolInput) =>
      request<AITool>('/tools', { method: 'POST', body: JSON.stringify(data) }),
    update: (id: string, data: Partial<ToolInput>) =>
      request<AITool>(`/tools/${id}`, { method: 'PUT', body: JSON.stringify(data) }),
    delete: (id: string) => request<void>(`/tools/${id}`, { method: 'DELETE' }),
  },
  sessions: {
    list: (params?: { status?: SessionStatus; projectId?: string; limit?: number }) => {
      const query = new URLSearchParams();
      if (params?.status) query.set('status', params.status);
      if (params?.projectId) query.set('projectId', params.projectId);
      if (params?.limit) query.set('limit', String(params.limit));
      const suffix = query.toString() ? `?${query.toString()}` : '';
      return request<WorkSession[]>(`/sessions${suffix}`);
    },
    active: () => request<WorkSession | null>('/sessions/active'),
    get: (id: string) => request<WorkSession>(`/sessions/${id}`),
    start: (data: StartSessionInput) =>
      request<WorkSession>('/sessions', { method: 'POST', body: JSON.stringify(data) }),
    end: (id: string, data: EndSessionInput) =>
      request<WorkSession>(`/sessions/${id}/end`, {
        method: 'POST',
        body: JSON.stringify(data),
      }),
  },
};
