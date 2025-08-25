import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    globals: true,
    sequence: {
      concurrent: false,
      shuffle: false,
    },
    pool: "threads", // single-threaded
    maxWorkers: 1, // no parallelism across files
  },
});
