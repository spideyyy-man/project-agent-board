import { Sequelize } from 'sequelize';
import { config } from './config';

export const sequelize = new Sequelize({
  dialect: 'postgres',
  host: config.db.host,
  port: config.db.port,
  database: config.db.name,
  username: config.db.user,
  password: config.db.password,
  logging: config.nodeEnv === 'development' ? console.log : false,
  pool: {
    max: 5,
    min: 0,
    acquire: 30000,
    idle: 10000,
  },
});

export async function connectDatabase(): Promise<void> {
  try {
    await sequelize.authenticate();
    console.log('Database connected successfully');
  } catch (error) {
    console.error('Database connection failed:', error);
    throw error;
  }
}

export async function syncDatabase(force: boolean = false): Promise<void> {
  try {
    await sequelize.sync({ force });
    console.log('Database synchronized');
  } catch (error) {
    console.error('Database sync failed:', error);
    throw error;
  }
}

export async function ensureIndexes(): Promise<void> {
  try {
    await sequelize.query(
      `CREATE UNIQUE INDEX IF NOT EXISTS work_sessions_single_active ON work_sessions (status) WHERE status = 'active'`
    );
  } catch (error) {
    console.error('Failed to create indexes:', error);
    throw error;
  }
}
