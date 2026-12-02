// See https://svelte.dev/docs/kit/types#app.d.ts
declare global {
  namespace App {
    interface PageState {
      /** A sheet or dialog is open, so Android's back button closes it. */
      overlay?: boolean;
    }
  }
}

export {};
