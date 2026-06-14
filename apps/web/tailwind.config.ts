import type { Config } from "tailwindcss";

const config: Config = {
  content: ["./app/**/*.{ts,tsx}", "./components/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        // Rust orange — used sparingly as the single accent colour.
        rust: {
          50: "#fbf3ef",
          100: "#f6e0d4",
          200: "#ecbda4",
          300: "#e09971",
          400: "#d67644",
          500: "#c8492a",
          600: "#b33d22",
          700: "#8f301a",
          800: "#6b2413",
          900: "#4a180d",
          DEFAULT: "#c8492a",
        },
      },
      fontFamily: {
        sans: [
          "ui-sans-serif",
          "system-ui",
          "-apple-system",
          "Segoe UI",
          "Roboto",
          "Helvetica Neue",
          "Arial",
          "sans-serif",
        ],
        mono: ["ui-monospace", "SFMono-Regular", "Menlo", "monospace"],
      },
    },
  },
  plugins: [],
};

export default config;
