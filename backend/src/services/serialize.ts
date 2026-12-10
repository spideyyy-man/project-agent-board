import {
  AIToolModel,
  ProjectAIToolModel,
  ProjectModel,
  SessionProjectAIToolModel,
  SessionProjectModel,
  WorkSessionModel,
} from '../db/models';
import { WhereOptions, Order } from 'sequelize';

export interface AIToolDTO {
  id: string;
  name: string;
  provider: string;
  icon: string;
  category: string;
  description: string;
}

export function toToolDTO(tool: AIToolModel): AIToolDTO {
  return {
    id: tool.id,
    name: tool.name,
    provider: tool.provider,
    icon: tool.icon,
    category: tool.category,
    description: tool.description,
  };
}

export interface ProjectDTO {
  id: string;
  name: string;
  description: string;
  icon: string;
  category: string;
  directory: string | null;
  status: string;
  notes: string;
  lastWorkedAt: string | null;
  createdAt: string;
  updatedAt: string;
  aiTools: AIToolDTO[];
}

function toProjectDTO(project: ProjectModel, tools: AIToolModel[]): ProjectDTO {
  return {
    id: project.id,
    name: project.name,
    description: project.description,
    icon: project.icon,
    category: project.category,
    directory: project.directory ?? null,
    status: project.status,
    notes: project.notes,
    lastWorkedAt: project.lastWorkedAt ? project.lastWorkedAt.toISOString() : null,
    createdAt: project.createdAt.toISOString(),
    updatedAt: project.updatedAt.toISOString(),
    aiTools: tools.map(toToolDTO),
  };
}

export async function loadProjectDTOs(options: {
  where?: WhereOptions;
  order?: Order;
  limit?: number;
} = {}): Promise<ProjectDTO[]> {
  const projects = await ProjectModel.findAll({
    where: options.where,
    order: options.order ?? [['createdAt', 'DESC']],
    limit: options.limit,
  });
  if (projects.length === 0) return [];

  const links = await ProjectAIToolModel.findAll({
    where: { projectId: projects.map((project) => project.id) },
    include: [{ model: AIToolModel, as: 'tool' }],
    order: [['createdAt', 'ASC']],
  });

  const toolsByProject = new Map<string, AIToolModel[]>();
  for (const link of links) {
    const tool = link.tool;
    if (!tool) continue;
    const list = toolsByProject.get(link.projectId) ?? [];
    list.push(tool);
    toolsByProject.set(link.projectId, list);
  }

  return projects.map((project) => toProjectDTO(project, toolsByProject.get(project.id) ?? []));
}

export async function loadProjectDTO(project: ProjectModel): Promise<ProjectDTO> {
  const links = await ProjectAIToolModel.findAll({
    where: { projectId: project.id },
    include: [{ model: AIToolModel, as: 'tool' }],
    order: [['createdAt', 'ASC']],
  });
  const tools = links
    .map((link) => link.tool)
    .filter((tool): tool is AIToolModel => Boolean(tool));
  return toProjectDTO(project, tools);
}

export interface SessionToolDTO {
  id: string;
  aiToolId: string | null;
  name: string;
  provider: string;
  icon: string | null;
}

export interface SessionProjectDTO {
  id: string;
  projectId: string | null;
  name: string;
  icon: string | null;
  position: number;
  statusAtEnd: string | null;
  addedAt: string;
  tools: SessionToolDTO[];
}

export interface SessionDTO {
  id: string;
  status: string;
  notes: string;
  startedAt: string;
  endedAt: string | null;
  projects: SessionProjectDTO[];
}

export async function loadSessionDTOs(sessions: WorkSessionModel[]): Promise<SessionDTO[]> {
  if (sessions.length === 0) return [];

  const sessionProjects = await SessionProjectModel.findAll({
    where: { sessionId: sessions.map((session) => session.id) },
    order: [
      ['position', 'ASC'],
      ['addedAt', 'ASC'],
    ],
  });

  const sessionTools = sessionProjects.length
    ? await SessionProjectAIToolModel.findAll({
        where: { sessionProjectId: sessionProjects.map((sessionProject) => sessionProject.id) },
        order: [['createdAt', 'ASC']],
      })
    : [];

  const toolsBySessionProject = new Map<string, SessionToolDTO[]>();
  for (const tool of sessionTools) {
    const list = toolsBySessionProject.get(tool.sessionProjectId) ?? [];
    list.push({
      id: tool.id,
      aiToolId: tool.aiToolId ?? null,
      name: tool.toolNameSnapshot,
      provider: tool.toolProviderSnapshot,
      icon: tool.toolIconSnapshot ?? null,
    });
    toolsBySessionProject.set(tool.sessionProjectId, list);
  }

  const projectsBySession = new Map<string, SessionProjectDTO[]>();
  for (const sessionProject of sessionProjects) {
    const list = projectsBySession.get(sessionProject.sessionId) ?? [];
    list.push({
      id: sessionProject.id,
      projectId: sessionProject.projectId ?? null,
      name: sessionProject.projectNameSnapshot,
      icon: sessionProject.projectIconSnapshot ?? null,
      position: sessionProject.position,
      statusAtEnd: sessionProject.statusAtEnd ?? null,
      addedAt: sessionProject.addedAt.toISOString(),
      tools: toolsBySessionProject.get(sessionProject.id) ?? [],
    });
    projectsBySession.set(sessionProject.sessionId, list);
  }

  return sessions.map((session) => ({
    id: session.id,
    status: session.status,
    notes: session.notes,
    startedAt: session.startedAt.toISOString(),
    endedAt: session.endedAt ? session.endedAt.toISOString() : null,
    projects: projectsBySession.get(session.id) ?? [],
  }));
}

export async function loadSessionDTO(session: WorkSessionModel): Promise<SessionDTO> {
  const [dto] = await loadSessionDTOs([session]);
  return dto;
}
