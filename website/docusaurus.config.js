// The documentation site: the pages of ../docs, the sidebar from their folders and front matter.
// `npm ci && npm run build` writes it to build/; `npm start` serves it while editing.
const { themes } = require("prism-react-renderer");

const repository = process.env.GITHUB_REPOSITORY ?? "scadra/passbolt-tauri";
const [owner, name] = repository.split("/");

/** @type {import('@docusaurus/types').Config} */
module.exports = {
  title: "Passbolt Desktop",
  favicon: "img/favicon.ico",
  tagline: "The Passbolt desktop application, built with Tauri v2, three isolated webviews and a system tray",
  url: `https://${owner}.github.io`,
  baseUrl: `/${name}/`,
  organizationName: owner,
  projectName: name,
  trailingSlash: false,
  onBrokenLinks: "throw",
  onBrokenAnchors: "throw",
  markdown: {
    // Plain Markdown: `<UUID>` and `{…}` in the pages are text, not JSX.
    format: "detect",
    // ```mermaid blocks are diagrams, as on GitHub.
    mermaid: true,
    hooks: { onBrokenMarkdownLinks: "throw" },
  },
  i18n: { defaultLocale: "en", locales: ["en"] },
  themes: ["@docusaurus/theme-mermaid"],
  presets: [
    [
      "classic",
      /** @type {import('@docusaurus/preset-classic').Options} */
      ({
        docs: {
          path: "../docs",
          routeBasePath: "/",
          sidebarPath: require.resolve("./sidebars.js"),
          editUrl: `https://github.com/${repository}/edit/master/`,
        },
        blog: false,
        pages: false,
        theme: { customCss: require.resolve("./src/css/custom.css") },
      }),
    ],
  ],
  themeConfig:
    /** @type {import('@docusaurus/preset-classic').ThemeConfig} */
    ({
      colorMode: { defaultMode: "dark", respectPrefersColorScheme: true },
      mermaid: { theme: { light: "neutral", dark: "dark" } },
      navbar: {
        title: "Desktop",
        logo: { alt: "Passbolt", src: "img/logo.svg", width: 120 },
        items: [
          { to: "/getting-started/installation", label: "Get started", position: "left" },
          { to: "/architecture", label: "Architecture", position: "left" },
          { to: "/ipc", label: "IPC", position: "left" },
          { to: "/security", label: "Security", position: "left" },
          { to: "/windows", label: "Windows app", position: "left" },
          { to: "/desktop", label: "passbolt-desktop", position: "left" },
          { to: "/roadmap", label: "Roadmap", position: "left" },
          { href: "https://www.passbolt.com/docs", label: "Passbolt docs", position: "right" },
          { href: `https://github.com/${repository}`, label: "GitHub", position: "right" },
        ],
      },
      footer: {
        style: "dark",
        logo: { alt: "Passbolt", src: "img/logo.svg", href: "https://www.passbolt.com", width: 120 },
        links: [
          {
            title: "Docs",
            items: [
              { label: "Get started", to: "/getting-started/installation" },
              { label: "Architecture", to: "/architecture" },
              { label: "IPC", to: "/ipc" },
              { label: "Security", to: "/security" },
              { label: "From the Windows app", to: "/windows" },
              { label: "passbolt-desktop", to: "/desktop" },
              { label: "Roadmap", to: "/roadmap" },
            ],
          },
          {
            title: "Community",
            items: [
              { label: "Forum", href: "https://community.passbolt.com" },
              { label: "Issues", href: `https://github.com/${repository}/issues` },
            ],
          },
          {
            title: "Passbolt",
            items: [
              { label: "passbolt.com", href: "https://www.passbolt.com" },
              { label: "Passbolt docs", href: "https://www.passbolt.com/docs" },
            ],
          },
        ],
        copyright: "AGPL-3.0. Passbolt is a registered trademark of Passbolt SA.",
      },
      prism: {
        theme: themes.github,
        darkTheme: themes.dracula,
        additionalLanguages: ["bash", "toml", "rust", "json"],
      },
    }),
};
