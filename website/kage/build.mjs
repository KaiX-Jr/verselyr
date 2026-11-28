import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const root = dirname(fileURLToPath(import.meta.url));
const vendor = join(root, "vendor", "threeui");
const site = join(root, "../../docs/kage");
const componentPath = join(vendor, "src/shaders/landing-pages/LandingPages.tsx");
const stylesheetPath = join(vendor, "src/shaders/threeui.css");

const manifest = JSON.parse(await readFile(join(root, "threeui-source.json"), "utf8"));
for (const { path, bytes, sha256 } of manifest.files) {
  const file = path.startsWith("public/") ? join(site, path.slice(7)) : join(vendor, path);
  const data = await readFile(file);
  if (data.length !== bytes || createHash("sha256").update(data).digest("hex") !== sha256) {
    throw new Error(`ThreeUI source does not match the registered revision: ${path}`);
  }
}

// The registered module also imports modules for other landing pages. Compile
// only Kage and its three authored dependencies from the byte-exact sources.
const source = await readFile(componentPath, "utf8");
const start = source.indexOf("export function KageLandingPage(");
const end = source.indexOf("\nexport function ", start + 1);
const originalUrl = 'sourceUrl="/landing-pages/kage.html"';
const component = source.slice(start, end);
if (start === -1 || end === -1 || !component.includes(originalUrl)) {
  throw new Error("Could not isolate KageLandingPage from the registered ThreeUI module");
}

// A relative URL keeps the complete document on the same origin and works
// when GitHub Pages serves this project beneath a repository subpath.
const kageModule = `
import { splitTypographyProps, usePageTypography, type PageTypographyProps } from "./pageTypography";
import { LandingPageFrame, type LandingPageProps } from "./LandingPageFrame";
import { KAGE_TYPOGRAPHY } from "./pageRecipes";
${component.replace(originalUrl, 'sourceUrl="./landing-pages/kage.html"')}
`;

await build({
  absWorkingDir: root,
  entryPoints: ["scene.tsx"],
  outdir: join(site, "assets"),
  bundle: true,
  format: "esm",
  jsx: "automatic",
  define: { "process.env.NODE_ENV": '"production"' },
  loader: { ".woff2": "dataurl" },
  minify: true,
  legalComments: "linked",
  plugins: [{
    name: "registered-threeui-kage",
    setup(builder) {
      builder.onResolve({ filter: /^@designcodeio\/threeui$/ }, () => ({
        path: componentPath,
        namespace: "registered-threeui",
      }));
      builder.onLoad({ filter: /.*/, namespace: "registered-threeui" }, () => ({
        contents: kageModule,
        loader: "tsx",
        resolveDir: dirname(componentPath),
      }));
      builder.onResolve({ filter: /^@designcodeio\/threeui\/style\.css$/ }, () => ({
        path: stylesheetPath,
      }));
    },
  }],
});
