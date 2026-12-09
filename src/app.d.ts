// See https://svelte.dev/docs/kit/types#app.d.ts
declare global {
  /** The app version from package.json, set by Vite. */
  const __APP_VERSION__: string;
  namespace App {
    interface PageState {
      /** A sheet or dialog is open, so Android's back button closes it. */
      overlay?: boolean;
    }
  }
}

export {};
