const LOG_PREFIX = "[orion]";

export const batchRejected = (error: unknown): string =>
  `Orion core rejected a DOM batch: ${error}`;

export const previewRunning = (backend: string): string =>
  `${LOG_PREFIX} preview running on ${backend}`;
