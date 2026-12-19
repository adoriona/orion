export class LintError extends Error {}

export const fail = (message: string): never => {
  throw new LintError(message);
};

export function catchLintError(run: () => void, onError: (message: string) => void): void {
  try {
    run();
  } catch (error) {
    if (!(error instanceof LintError)) throw error;
    onError(error.message);
  }
}
