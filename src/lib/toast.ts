import { writable } from 'svelte/store';

export const globalError = writable('');

let timer: ReturnType<typeof setTimeout> | null = null;

export function showError(msg: string) {
  globalError.set(msg);
  if (timer) clearTimeout(timer);
  timer = setTimeout(() => {
    globalError.set('');
    timer = null;
  }, 8000);
}

export function clearError() {
  globalError.set('');
  if (timer) { clearTimeout(timer); timer = null; }
}
