import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from 'react';
import { api } from '../services/api';
import type { AITool, Project, WorkSession } from '../types';

interface WorkspaceValue {
  projects: Project[];
  tools: AITool[];
  activeSession: WorkSession | null;
  loading: boolean;
  error: string | null;
  refresh: () => Promise<void>;
  endSessionOpen: boolean;
  openEndSession: () => void;
  closeEndSession: () => void;
}

const WorkspaceContext = createContext<WorkspaceValue | null>(null);

export function WorkspaceProvider({ children }: { children: ReactNode }) {
  const [projects, setProjects] = useState<Project[]>([]);
  const [tools, setTools] = useState<AITool[]>([]);
  const [activeSession, setActiveSession] = useState<WorkSession | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [endSessionOpen, setEndSessionOpen] = useState(false);

  const refresh = useCallback(async () => {
    try {
      const [projectsData, toolsData, activeData] = await Promise.all([
        api.projects.list(),
        api.tools.list(),
        api.sessions.active(),
      ]);
      setProjects(projectsData);
      setTools(toolsData);
      setActiveSession(activeData);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load workspace');
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const openEndSession = useCallback(() => setEndSessionOpen(true), []);
  const closeEndSession = useCallback(() => setEndSessionOpen(false), []);

  const value = useMemo(
    () => ({
      projects,
      tools,
      activeSession,
      loading,
      error,
      refresh,
      endSessionOpen,
      openEndSession,
      closeEndSession,
    }),
    [
      projects,
      tools,
      activeSession,
      loading,
      error,
      refresh,
      endSessionOpen,
      openEndSession,
      closeEndSession,
    ]
  );

  return <WorkspaceContext.Provider value={value}>{children}</WorkspaceContext.Provider>;
}

export function useWorkspace(): WorkspaceValue {
  const ctx = useContext(WorkspaceContext);
  if (!ctx) throw new Error('useWorkspace must be used within WorkspaceProvider');
  return ctx;
}
