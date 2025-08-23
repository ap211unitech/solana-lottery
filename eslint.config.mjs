import { FlatCompat } from "@eslint/eslintrc";
import nextPlugin from "@next/eslint-plugin-next";
import importPlugin from "eslint-plugin-import";
import prettier from "eslint-plugin-prettier";
import reactHooks from "eslint-plugin-react-hooks";
import simpleImportSort from "eslint-plugin-simple-import-sort";
import { dirname } from "path";
import { fileURLToPath } from "url";

import prettierConfig from "./prettier.config.js";

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

const compat = new FlatCompat({
  baseDirectory: __dirname,
  recommendedConfig: false,
});

const eslintConfig = [
  // ✅ Ignore patterns must be top-level
  {
    ignores: ["anchor/*", "node_modules/*", ".next/*", "dist/*"],
  },

  // ✅ Define all plugins
  {
    plugins: {
      "react-hooks": reactHooks,
      "@next/next": nextPlugin,
      prettier,
      "simple-import-sort": simpleImportSort,
      import: importPlugin,
    },
    rules: {
      "react-hooks/rules-of-hooks": "error",
      "react-hooks/exhaustive-deps": "warn",
      "prettier/prettier": ["error", prettierConfig],
      semi: ["error", "always"],

      "@typescript-eslint/no-unused-vars": ["error", { argsIgnorePattern: "^_", varsIgnorePattern: "^_" }],
      "no-unused-vars": ["warn", { argsIgnorePattern: "^_" }],

      "@next/next/no-html-link-for-pages": "error",
      "simple-import-sort/imports": "error",
      "simple-import-sort/exports": "error",

      "import/order": [
        "warn",
        {
          groups: [["builtin", "external"], ["internal"], ["parent", "sibling", "index"]],
          "newlines-between": "always",
        },
      ],
    },
  },

  // ✅ Next.js configs from compat
  ...compat.extends("next/core-web-vitals", "next/typescript"),
];

export default eslintConfig;
