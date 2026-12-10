import { useCallback, useState } from 'react';
import { useToast } from './Toast';

interface ActionOptions {
  success?: string;
}

export function useAction<T extends unknown[]>(
  fn: (...args: T) => Promise<unknown>,
  options?: ActionOptions
) {
  const { notify } = useToast();
  const [pending, setPending] = useState(false);

  const run = useCallback(
    async (...args: T) => {
      setPending(true);
      try {
        await fn(...args);
        if (options?.success) notify(options.success, 'success');
        return true;
      } catch (error) {
        notify(error instanceof Error ? error.message : 'Something went wrong', 'error');
        return false;
      } finally {
        setPending(false);
      }
    },
    [fn, notify, options?.success]
  );

  return { run, pending };
}
