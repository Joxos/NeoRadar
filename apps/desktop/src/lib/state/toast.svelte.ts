const TOAST_DURATION_MS = 2800;

/** One transient confirmation/error message at a time. */
export class ToastController {
  message = $state<string | null>(null);

  #timer: ReturnType<typeof setTimeout> | null = null;

  notify(text: string): void {
    this.message = text;
    if (this.#timer) {
      clearTimeout(this.#timer);
    }
    this.#timer = setTimeout(() => {
      this.message = null;
      this.#timer = null;
    }, TOAST_DURATION_MS);
  }

  dispose(): void {
    if (this.#timer) {
      clearTimeout(this.#timer);
    }
    this.#timer = null;
    this.message = null;
  }
}
