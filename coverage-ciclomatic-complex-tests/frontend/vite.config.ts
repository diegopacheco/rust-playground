import { tanstackRouter } from "@tanstack/router-plugin/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

const port = Number(process.env.PORT ?? 3090);
const proxy = { "/api": process.env.BACKEND_URL ?? "http://127.0.0.1:8090" };

export default defineConfig({
  plugins: [tanstackRouter({ target: "react", autoCodeSplitting: true }), react()],
  server: { port, strictPort: true, proxy },
  preview: { port, strictPort: true, proxy },
});
