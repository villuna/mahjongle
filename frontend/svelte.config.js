/** @type {import("@sveltejs/vite-plugin-svelte").SvelteConfig} */

import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

const config = {
  preprocessCSS: [
    vitePreprocess({
      style: true,
      script: false,
    }),
  ],
};

export default config;
