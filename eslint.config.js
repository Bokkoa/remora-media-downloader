import js from "@eslint/js";
import tseslint from "typescript-eslint";

export default tseslint.config(
  { ignores: ["dist/", "node_modules/", "src-tauri/", "specs/", "docs/", "public/"] },
  js.configs.recommended,
  ...tseslint.configs.recommended,
);
