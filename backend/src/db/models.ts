import { DataTypes, Model, Optional } from 'sequelize';
import { sequelize } from '../db';
import { EndProjectStatus, ProjectStatus, SessionStatus } from '../types';

interface ProjectAttributes {
  id: string;
  name: string;
  description: string;
  icon: string;
  category: string;
  directory?: string | null;
  status: ProjectStatus;
  notes: string;
  lastWorkedAt?: Date | null;
  createdAt?: Date;
  updatedAt?: Date;
}

interface ProjectCreationAttributes
  extends Optional<
    ProjectAttributes,
    'id' | 'description' | 'icon' | 'category' | 'directory' | 'status' | 'notes' | 'lastWorkedAt' | 'createdAt' | 'updatedAt'
  > {}

class ProjectModel extends Model<ProjectAttributes, ProjectCreationAttributes> implements ProjectAttributes {
  public id!: string;
  public name!: string;
  public description!: string;
  public icon!: string;
  public category!: string;
  public directory?: string | null;
  public status!: ProjectStatus;
  public notes!: string;
  public lastWorkedAt?: Date | null;
  public readonly createdAt!: Date;
  public readonly updatedAt!: Date;
}

ProjectModel.init(
  {
    id: { type: DataTypes.UUID, defaultValue: DataTypes.UUIDV4, primaryKey: true },
    name: { type: DataTypes.STRING(120), allowNull: false },
    description: { type: DataTypes.TEXT, defaultValue: '' },
    icon: { type: DataTypes.STRING(16), defaultValue: '▦' },
    category: { type: DataTypes.STRING(60), defaultValue: '' },
    directory: { type: DataTypes.TEXT, allowNull: true },
    status: {
      type: DataTypes.ENUM(...Object.values(ProjectStatus)),
      defaultValue: ProjectStatus.PLANNED,
      allowNull: false,
    },
    notes: { type: DataTypes.TEXT, defaultValue: '' },
    lastWorkedAt: { type: DataTypes.DATE, allowNull: true },
  },
  {
    sequelize,
    modelName: 'project',
    tableName: 'projects',
    timestamps: true,
    indexes: [{ fields: ['status'] }, { fields: ['lastWorkedAt'] }],
  }
);

interface AIToolAttributes {
  id: string;
  name: string;
  provider: string;
  icon: string;
  category: string;
  description: string;
  createdAt?: Date;
  updatedAt?: Date;
}

interface AIToolCreationAttributes
  extends Optional<AIToolAttributes, 'id' | 'provider' | 'icon' | 'category' | 'description' | 'createdAt' | 'updatedAt'> {}

class AIToolModel extends Model<AIToolAttributes, AIToolCreationAttributes> implements AIToolAttributes {
  public id!: string;
  public name!: string;
  public provider!: string;
  public icon!: string;
  public category!: string;
  public description!: string;
  public readonly createdAt!: Date;
  public readonly updatedAt!: Date;
}

AIToolModel.init(
  {
    id: { type: DataTypes.UUID, defaultValue: DataTypes.UUIDV4, primaryKey: true },
    name: { type: DataTypes.STRING(80), allowNull: false },
    provider: { type: DataTypes.STRING(80), defaultValue: '' },
    icon: { type: DataTypes.STRING(16), defaultValue: '✦' },
    category: { type: DataTypes.STRING(40), defaultValue: 'Other' },
    description: { type: DataTypes.TEXT, defaultValue: '' },
  },
  {
    sequelize,
    modelName: 'aiTool',
    tableName: 'ai_tools',
    timestamps: true,
    indexes: [{ fields: ['name'] }],
  }
);

interface ProjectAIToolAttributes {
  id: string;
  projectId: string;
  aiToolId: string;
  createdAt?: Date;
}

interface ProjectAIToolCreationAttributes extends Optional<ProjectAIToolAttributes, 'id' | 'createdAt'> {}

class ProjectAIToolModel
  extends Model<ProjectAIToolAttributes, ProjectAIToolCreationAttributes>
  implements ProjectAIToolAttributes
{
  public id!: string;
  public projectId!: string;
  public aiToolId!: string;
  public readonly createdAt!: Date;
  declare tool?: AIToolModel;
}

ProjectAIToolModel.init(
  {
    id: { type: DataTypes.UUID, defaultValue: DataTypes.UUIDV4, primaryKey: true },
    projectId: { type: DataTypes.UUID, allowNull: false },
    aiToolId: { type: DataTypes.UUID, allowNull: false },
  },
  {
    sequelize,
    modelName: 'projectAITool',
    tableName: 'project_ai_tools',
    timestamps: true,
    updatedAt: false,
    indexes: [{ unique: true, fields: ['projectId', 'aiToolId'] }, { fields: ['projectId'] }],
  }
);

interface WorkSessionAttributes {
  id: string;
  startedAt: Date;
  endedAt?: Date | null;
  status: SessionStatus;
  notes: string;
  createdAt?: Date;
  updatedAt?: Date;
}

interface WorkSessionCreationAttributes
  extends Optional<WorkSessionAttributes, 'id' | 'startedAt' | 'endedAt' | 'status' | 'notes' | 'createdAt' | 'updatedAt'> {}

class WorkSessionModel extends Model<WorkSessionAttributes, WorkSessionCreationAttributes> implements WorkSessionAttributes {
  public id!: string;
  public startedAt!: Date;
  public endedAt?: Date | null;
  public status!: SessionStatus;
  public notes!: string;
  public readonly createdAt!: Date;
  public readonly updatedAt!: Date;
  declare sessionProjects?: SessionProjectModel[];
}

WorkSessionModel.init(
  {
    id: { type: DataTypes.UUID, defaultValue: DataTypes.UUIDV4, primaryKey: true },
    startedAt: { type: DataTypes.DATE, allowNull: false, defaultValue: DataTypes.NOW },
    endedAt: { type: DataTypes.DATE, allowNull: true },
    status: {
      type: DataTypes.ENUM(...Object.values(SessionStatus)),
      allowNull: false,
      defaultValue: SessionStatus.ACTIVE,
    },
    notes: { type: DataTypes.TEXT, defaultValue: '' },
  },
  {
    sequelize,
    modelName: 'workSession',
    tableName: 'work_sessions',
    timestamps: true,
    indexes: [{ fields: ['status'] }, { fields: ['startedAt'] }],
  }
);

interface SessionProjectAttributes {
  id: string;
  sessionId: string;
  projectId?: string | null;
  projectNameSnapshot: string;
  projectIconSnapshot?: string | null;
  position: number;
  statusAtEnd?: EndProjectStatus | null;
  addedAt: Date;
  createdAt?: Date;
  updatedAt?: Date;
}

interface SessionProjectCreationAttributes
  extends Optional<
    SessionProjectAttributes,
    'id' | 'projectId' | 'projectIconSnapshot' | 'position' | 'statusAtEnd' | 'addedAt' | 'createdAt' | 'updatedAt'
  > {}

class SessionProjectModel
  extends Model<SessionProjectAttributes, SessionProjectCreationAttributes>
  implements SessionProjectAttributes
{
  public id!: string;
  public sessionId!: string;
  public projectId?: string | null;
  public projectNameSnapshot!: string;
  public projectIconSnapshot?: string | null;
  public position!: number;
  public statusAtEnd?: EndProjectStatus | null;
  public addedAt!: Date;
  public readonly createdAt!: Date;
  public readonly updatedAt!: Date;
  declare session?: WorkSessionModel;
  declare sessionTools?: SessionProjectAIToolModel[];
  declare project?: ProjectModel | null;
}

SessionProjectModel.init(
  {
    id: { type: DataTypes.UUID, defaultValue: DataTypes.UUIDV4, primaryKey: true },
    sessionId: { type: DataTypes.UUID, allowNull: false },
    projectId: { type: DataTypes.UUID, allowNull: true },
    projectNameSnapshot: { type: DataTypes.STRING(120), allowNull: false },
    projectIconSnapshot: { type: DataTypes.STRING(16), allowNull: true },
    position: { type: DataTypes.INTEGER, allowNull: false, defaultValue: 0 },
    statusAtEnd: {
      type: DataTypes.ENUM(...Object.values(EndProjectStatus)),
      allowNull: true,
    },
    addedAt: { type: DataTypes.DATE, allowNull: false, defaultValue: DataTypes.NOW },
  },
  {
    sequelize,
    modelName: 'sessionProject',
    tableName: 'session_projects',
    timestamps: true,
    indexes: [
      { unique: true, fields: ['sessionId', 'projectId'] },
      { fields: ['sessionId'] },
      { fields: ['projectId'] },
    ],
  }
);

interface SessionProjectAIToolAttributes {
  id: string;
  sessionProjectId: string;
  aiToolId?: string | null;
  toolNameSnapshot: string;
  toolProviderSnapshot: string;
  toolIconSnapshot?: string | null;
  createdAt?: Date;
}

interface SessionProjectAIToolCreationAttributes
  extends Optional<SessionProjectAIToolAttributes, 'id' | 'aiToolId' | 'toolProviderSnapshot' | 'toolIconSnapshot' | 'createdAt'> {}

class SessionProjectAIToolModel
  extends Model<SessionProjectAIToolAttributes, SessionProjectAIToolCreationAttributes>
  implements SessionProjectAIToolAttributes
{
  public id!: string;
  public sessionProjectId!: string;
  public aiToolId?: string | null;
  public toolNameSnapshot!: string;
  public toolProviderSnapshot!: string;
  public toolIconSnapshot?: string | null;
  public readonly createdAt!: Date;
  declare tool?: AIToolModel | null;
}

SessionProjectAIToolModel.init(
  {
    id: { type: DataTypes.UUID, defaultValue: DataTypes.UUIDV4, primaryKey: true },
    sessionProjectId: { type: DataTypes.UUID, allowNull: false },
    aiToolId: { type: DataTypes.UUID, allowNull: true },
    toolNameSnapshot: { type: DataTypes.STRING(80), allowNull: false },
    toolProviderSnapshot: { type: DataTypes.STRING(80), defaultValue: '' },
    toolIconSnapshot: { type: DataTypes.STRING(16), allowNull: true },
  },
  {
    sequelize,
    modelName: 'sessionProjectAITool',
    tableName: 'session_project_ai_tools',
    timestamps: true,
    updatedAt: false,
    indexes: [{ fields: ['sessionProjectId'] }, { fields: ['aiToolId'] }],
  }
);

ProjectModel.hasMany(ProjectAIToolModel, { foreignKey: 'projectId', as: 'toolLinks', onDelete: 'CASCADE' });
ProjectAIToolModel.belongsTo(ProjectModel, { foreignKey: 'projectId', onDelete: 'CASCADE' });
ProjectAIToolModel.belongsTo(AIToolModel, { foreignKey: 'aiToolId', as: 'tool', onDelete: 'CASCADE' });
AIToolModel.hasMany(ProjectAIToolModel, { foreignKey: 'aiToolId', as: 'projectLinks', onDelete: 'CASCADE' });

WorkSessionModel.hasMany(SessionProjectModel, { foreignKey: 'sessionId', as: 'sessionProjects', onDelete: 'CASCADE' });
SessionProjectModel.belongsTo(WorkSessionModel, { foreignKey: 'sessionId', as: 'session', onDelete: 'CASCADE' });
SessionProjectModel.belongsTo(ProjectModel, { foreignKey: 'projectId', as: 'project', onDelete: 'SET NULL' });
SessionProjectModel.hasMany(SessionProjectAIToolModel, {
  foreignKey: 'sessionProjectId',
  as: 'sessionTools',
  onDelete: 'CASCADE',
});
SessionProjectAIToolModel.belongsTo(SessionProjectModel, {
  foreignKey: 'sessionProjectId',
  as: 'sessionProject',
  onDelete: 'CASCADE',
});
SessionProjectAIToolModel.belongsTo(AIToolModel, { foreignKey: 'aiToolId', as: 'tool', onDelete: 'SET NULL' });

export {
  ProjectModel,
  AIToolModel,
  ProjectAIToolModel,
  WorkSessionModel,
  SessionProjectModel,
  SessionProjectAIToolModel,
};
