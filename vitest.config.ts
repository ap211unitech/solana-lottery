import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    globals: true,
    sequence: {
      concurrent: false,
      shuffle: false,
    },
    testTimeout: 200000,
    pool: "threads", // single-threaded
    maxWorkers: 1, // no parallelism across files
  },
});
