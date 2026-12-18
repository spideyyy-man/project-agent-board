import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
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
  const refreshSequence = useRef(0);

  const refresh = useCallback(async () => {
    const sequence = ++refreshSequence.current;
    try {
      const [projectsData, toolsData, activeData] = await Promise.all([
        api.projects.list(),
        api.tools.list(),
        api.sessions.active(),
      ]);
      // Ignore older responses when multiple refreshes overlap.
      if (sequence !== refreshSequence.current) return;
      setProjects(projectsData);
      setTools(toolsData);
      setActiveSession(activeData);
      setError(null);
    } catch (err) {
      if (sequence === refreshSequence.current) {
        setError(err instanceof Error ? err.message : 'Failed to load workspace');
      }
    } finally {
      if (sequence === refreshSequence.current) setLoading(false);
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
