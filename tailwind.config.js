/** @type {import('tailwindcss').Config} */
module.exports = {
  content: ["./index.html", "./src/**/*.rs"],
  safelist: [
    "tilt-card--grove",
    "tilt-card--millpond",
    "tilt-card--moana",
    "tilt-card--abyss",
    "footer-badge--large",
    "footer-badge--small",
  ],
  theme: {
    extend: {
      colors: {
        paper: "#f5f6f3",
        ink: "#0a0a0a",
        navy: "#002642",
        flame: "#ff5c29",
        moana: "#0090f8",
        millpond: "#b2dfff",
        grove: "#566246",
        dunes: "#dfe3d8",
        spark: "#c3ff44",
      },
      fontFamily: {
        sans: ["PP Mori", "Arial", "sans-serif"],
      },
    },
  },
  corePlugins: {
    // Use the project's own .container rules from styles/tailwind.css.
    container: false,
  },
  plugins: [],
};
