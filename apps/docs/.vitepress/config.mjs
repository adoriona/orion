import { defineConfig } from "vitepress";

const REPO = "https://github.com/adoriona/orion";
const BASE = process.env.ORION_DOCS_BASE ?? "/";

const ADRS = [
  ["0001", "rust-core-with-c-api"],
  ["0002", "quickjs-ng-without-jit"],
  ["0003", "minimal-dom-react-first"],
  ["0004", "styles-compiled-at-build-time"],
  ["0005", "wasm-preview-on-canvas"],
  ["0006", "host-bridge-key-subscriptions"],
  ["0007", "community-ui-permissions"],
  ["0008", "repository-layout"],
  ["0009", "host-bridge-protocol"],
  ["0010", "spatial-focus-model"],
];

const ADR_TITLES = {
  en: [
    "Rust core with a C API",
    "QuickJS-ng without JIT",
    "A declared minimal DOM, React first",
    "Styles compiled at build time",
    "WASM preview on a canvas",
    "Host bridge through key subscriptions",
    "Permissions for community UIs",
    "Repository layout",
    "Host bridge protocol and host.d.ts",
    "Spatial focus model",
  ],
  es: [
    "Núcleo en Rust con API en C",
    "QuickJS-ng sin JIT",
    "DOM mínimo declarado, React primero",
    "Estilos compilados al construir",
    "Vista previa en WASM sobre canvas",
    "Puente con el host por suscripciones",
    "Permisos para UIs de la comunidad",
    "Estructura del repositorio",
    "Protocolo del puente y host.d.ts",
    "Modelo de foco espacial",
  ],
};

function adrItems(prefix, lang) {
  return ADRS.map(([number, slug], i) => ({
    text: `${number}. ${ADR_TITLES[lang][i]}`,
    link: `${prefix}/adr/${number}-${slug}`,
  }));
}

function sidebar(prefix, lang, t) {
  return [
    {
      text: t.start,
      items: [
        { text: t.intro, link: `${prefix}/` },
        { text: t.setup, link: `${prefix}/getting-started/setup` },
        { text: t.embedding, link: `${prefix}/getting-started/embedding` },
      ],
    },
    {
      text: t.architecture,
      items: [
        { text: t.overview, link: `${prefix}/architecture/overview` },
        { text: t.layout, link: `${prefix}/architecture/repository-layout` },
        { text: t.css, link: `${prefix}/architecture/css` },
        { text: t.text, link: `${prefix}/architecture/text` },
        { text: t.preview, link: `${prefix}/architecture/preview` },
        { text: t.input, link: `${prefix}/architecture/input` },
        { text: t.animations, link: `${prefix}/architecture/animations` },
        { text: t.images, link: `${prefix}/architecture/images` },
        { text: t.accessibility, link: `${prefix}/architecture/accessibility` },
        { text: t.hostBridge, link: `${prefix}/architecture/host-bridge` },
        { text: t.cApi, link: `${prefix}/architecture/c-api` },
        { text: t.frameworks, link: `${prefix}/architecture/frameworks` },
        { text: t.jsEngines, link: `${prefix}/architecture/js-engines` },
        { text: t.benchmarks, link: `${prefix}/architecture/benchmarks` },
      ],
    },
    {
      text: t.conventions,
      items: [
        { text: t.code, link: `${prefix}/conventions/code` },
        { text: t.commits, link: `${prefix}/conventions/commits` },
        { text: t.contributing, link: `${prefix}/contributing` },
      ],
    },
    {
      text: t.project,
      items: [
        { text: t.roadmap, link: `${prefix}/roadmap` },
        { text: t.adrs, link: `${prefix}/adr/`, collapsed: true, items: adrItems(prefix, lang) },
      ],
    },
  ];
}

function nav(prefix, t) {
  return [
    { text: t.guide, link: `${prefix}/getting-started/setup` },
    { text: t.architecture, link: `${prefix}/architecture/overview` },
    { text: t.roadmap, link: `${prefix}/roadmap` },
    { text: t.adrs, link: `${prefix}/adr/` },
  ];
}

const EN = {
  start: "Getting started",
  intro: "Introduction",
  setup: "Setup",
  embedding: "Embedding Orion",
  guide: "Guide",
  architecture: "Architecture",
  overview: "Overview",
  layout: "Repository layout",
  css: "CSS subset",
  text: "Text",
  preview: "Live preview",
  input: "Input and focus",
  animations: "Animations",
  images: "Images",
  accessibility: "Accessibility",
  hostBridge: "Host bridge",
  cApi: "C API",
  frameworks: "Frameworks",
  jsEngines: "JS engines",
  benchmarks: "Benchmarks",
  conventions: "Conventions",
  code: "Code",
  commits: "Commits",
  contributing: "Contributing",
  project: "Project",
  roadmap: "Roadmap",
  adrs: "Decisions",
};

const ES = {
  start: "Primeros pasos",
  intro: "Introducción",
  setup: "Preparar el entorno",
  embedding: "Integrar Orion",
  guide: "Guía",
  architecture: "Arquitectura",
  overview: "Visión general",
  layout: "Estructura del repositorio",
  css: "Subconjunto de CSS",
  text: "Texto",
  preview: "Vista previa",
  input: "Entrada y foco",
  animations: "Animaciones",
  images: "Imágenes",
  accessibility: "Accesibilidad",
  hostBridge: "Puente con el host",
  cApi: "API de C",
  frameworks: "Frameworks",
  jsEngines: "Motores JS",
  benchmarks: "Mediciones",
  conventions: "Convenciones",
  code: "Código",
  commits: "Commits",
  contributing: "Cómo contribuir",
  project: "Proyecto",
  roadmap: "Hoja de ruta",
  adrs: "Decisiones",
};

export default defineConfig({
  title: "Orion",
  base: BASE,
  cleanUrls: true,
  lastUpdated: false,
  locales: {
    root: {
      label: "English",
      lang: "en",
      description: "An embeddable UI runtime with its own renderer.",
      themeConfig: {
        nav: nav("", EN),
        sidebar: sidebar("", "en", EN),
        editLink: { pattern: `${REPO}/edit/main/apps/docs/:path`, text: "Edit this page" },
      },
    },
    es: {
      label: "Español",
      lang: "es",
      description: "Un runtime de UI embebible, con renderizado propio.",
      themeConfig: {
        nav: nav("/es", ES),
        sidebar: sidebar("/es", "es", ES),
        editLink: { pattern: `${REPO}/edit/main/apps/docs/:path`, text: "Editar esta página" },
        outline: { label: "En esta página" },
        docFooter: { prev: "Anterior", next: "Siguiente" },
        darkModeSwitchLabel: "Apariencia",
        sidebarMenuLabel: "Menú",
        returnToTopLabel: "Volver arriba",
        langMenuLabel: "Idioma",
        footer: { message: "Publicado bajo la licencia Apache-2.0." },
      },
    },
  },
  themeConfig: {
    socialLinks: [{ icon: "github", link: REPO }],
    search: {
      provider: "local",
      options: {
        locales: {
          es: {
            translations: {
              button: { buttonText: "Buscar", buttonAriaLabel: "Buscar" },
              modal: {
                noResultsText: "Sin resultados para",
                resetButtonTitle: "Borrar búsqueda",
                footer: { selectText: "elegir", navigateText: "moverse", closeText: "cerrar" },
              },
            },
          },
        },
      },
    },
    footer: {
      message: "Released under the Apache-2.0 license.",
    },
  },
});
