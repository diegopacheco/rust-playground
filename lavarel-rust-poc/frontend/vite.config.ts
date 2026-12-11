import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import { tanstackRouter } from "@tanstack/router-plugin/vite";

const port = Number(process.env.FRONTEND_PORT ?? 5173);

export default defineConfig({
  plugins: [tanstackRouter({ target: "react", autoCodeSplitting: true }), react()],
  server: { port, strictPort: true },
  preview: { port, strictPort: true },
});
