module.exports = {
  root: true,
  env: {
    browser: true,
    es2022: true,
    node: true,
  },
  parserOptions: {
    ecmaVersion: "latest",
    sourceType: "module",
  },
  settings: {
    react: {
      version: "detect",
    },
  },
  extends: [
    "eslint:recommended",
    "plugin:react/recommended",
    "plugin:react-hooks/recommended",
    "prettier",
  ],
  plugins: ["react-refresh"],
  ignorePatterns: ["dist", "out", "build", "node_modules", "*.config.js", "*.config.cjs"],
  rules: {
    "react/react-in-jsx-scope": "off",
    "react/prop-types": "off",

    // Vite / React Fast Refresh
    "react-refresh/only-export-components": ["warn", { allowConstantExport: true }],

    // Electron często używa require w plikach main/preload
    "no-undef": "off",
  },
  overrides: [
    {
      files: ["src/main/**/*.{js,jsx}", "src/preload/**/*.{js,jsx}"],
      env: {
        node: true,
        browser: false,
      },
    },
    {
      files: ["src/renderer/**/*.{js,jsx}"],
      env: {
        browser: true,
        node: false,
      },
    },
  ],
};
