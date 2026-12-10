export type ProjectStatus = 'planned' | 'active' | 'paused' | 'completed' | 'archived';
export type SessionStatus = 'active' | 'completed';
export type EndProjectStatus = 'active' | 'paused' | 'completed';

export interface AITool {
  id: string;
  name: string;
  provider: string;
  icon: string;
  category: string;
  description: string;
}

export interface Project {
  id: string;
  name: string;
  description: string;
  icon: string;
  category: string;
  directory: string | null;
  status: ProjectStatus;
  notes: string;
  lastWorkedAt: string | null;
  createdAt: string;
  updatedAt: string;
  aiTools: AITool[];
}

export interface SessionTool {
  id: string;
  aiToolId: string | null;
  name: string;
  provider: string;
  icon: string | null;
}

export interface SessionProject {
  id: string;
  projectId: string | null;
  name: string;
  icon: string | null;
  position: number;
  statusAtEnd: EndProjectStatus | null;
  addedAt: string;
  tools: SessionTool[];
}

export interface WorkSession {
  id: string;
  status: SessionStatus;
  notes: string;
  startedAt: string;
  endedAt: string | null;
  projects: SessionProject[];
}

export interface OverviewStats {
  total: number;
  planned: number;
  active: number;
  paused: number;
  completed: number;
  archived: number;
}

export interface OverviewData {
  stats: OverviewStats;
  activeSession: WorkSession | null;
  resumeProjects: Project[];
  recentSessions: WorkSession[];
}

export interface SessionHistoryTool {
  id: string;
  name: string;
  provider: string;
  icon: string | null;
}

export interface ProjectSessionHistory {
  sessionId: string;
  startedAt: string;
  endedAt: string | null;
  status: SessionStatus;
  notes: string;
  statusAtEnd: EndProjectStatus | null;
  tools: SessionHistoryTool[];
}

export interface ProjectDetailData extends Project {
  sessions: ProjectSessionHistory[];
}

export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  error?: string;
  code?: string;
}
