import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  test: {
    environment: "happy-dom",
    setupFiles: ["./src/test/setup.ts"],
    projects: [
      {
        extends: true,
        test: {
          name: "unit",
          include: ["src/**/*.test.{ts,tsx}"],
          exclude: ["src/**/*.it.test.{ts,tsx}", "src/**/*.prop.test.{ts,tsx}"],
        },
      },
      { extends: true, test: { name: "property", include: ["src/**/*.prop.test.{ts,tsx}"] } },
      { extends: true, test: { name: "integration", include: ["src/**/*.it.test.{ts,tsx}"], environment: "node" } },
    ],
    coverage: {
      provider: "v8",
      include: ["src/**/*.{ts,tsx}"],
      exclude: ["src/**/*.test.{ts,tsx}", "src/test/**", "src/main.tsx", "src/routeTree.gen.ts", "src/routes/**", "src/env.d.ts"],
      reporter: ["text", "json-summary"],
      reportsDirectory: "coverage",
      thresholds: { lines: 80, branches: 70 },
    },
  },
});
