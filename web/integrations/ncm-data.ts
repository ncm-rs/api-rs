// Calls `ncm-gen site-data` and exposes the snapshot as Vite virtual modules.
// The snapshot never touches disk: it is one JSON envelope on stdout, cached in
// memory for the dev server and the build.

import { execFileSync } from 'node:child_process';
import {
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  rmSync,
} from 'node:fs';
import { fileURLToPath } from 'node:url';
import { join, resolve } from 'node:path';
import type { AstroIntegration } from 'astro';

const web = fileURLToPath(new URL('..', import.meta.url));
const repo = resolve(web, '..');
const base = process.env.SITE_BASE ?? '/';
const CACHE = '__ncmSnapshot';

const MODULES: Record<string, string> = {
  'virtual:ncm/site': 'site',
  'virtual:ncm/spec': 'spec',
};

export function loadNcm(): any {
  const global = globalThis as any;
  if (global[CACHE]) {
    return global[CACHE];
  }

  const stdout = execFileSync(
    process.env.CARGO ?? 'cargo',
    [
      'run', '--quiet', '--locked', '-p', 'ncm-gen', '--',
      'site-data', '--base', base,
    ],
    { cwd: repo, maxBuffer: 256 * 1024 * 1024 },
  );

  global[CACHE] = JSON.parse(stdout.toString('utf8'));
  return global[CACHE];
}

function copyOpenapi() {
  const openapi = join(repo, 'openapi/openapi.json');
  if (existsSync(openapi)) {
    mkdirSync(join(web, 'public/api'), { recursive: true });
    cpSync(openapi, join(web, 'public/api/openapi.json'));
  }
}

function copyRustdoc(target: string) {
  const rustdoc = join(repo, 'target/doc');
  if (!existsSync(rustdoc)) {
    return;
  }

  // Keep the Astro-generated /rustdoc/ landing page; only replace the
  // cargo-doc tree next to it.
  mkdirSync(target, { recursive: true });
  cpSync(rustdoc, target, { recursive: true });

  const keep = new Set([
    'ncm_api',
    'ncm_core',
    'ncm_crypto',
    'ncm_flows',
    'ncm_transport_reqwest',
    'src',
    'static.files',
    'trait.impl',
    'type.impl',
  ]);
  for (const entry of readdirSync(target, { withFileTypes: true })) {
    if (entry.isDirectory() && !keep.has(entry.name)) {
      rmSync(join(target, entry.name), { recursive: true, force: true });
    }
  }
}

export default function ncmData(): AstroIntegration {
  return {
    name: 'ncm-data',
    hooks: {
      'astro:config:setup': ({ updateConfig, command }) => {
        loadNcm();
        copyOpenapi();
        if (command === 'dev') {
          copyRustdoc(join(web, 'public/rustdoc'));
        } else {
          // A stale public/rustdoc from a previous dev run would be copied into
          // dist before Pagefind indexes it.
          rmSync(join(web, 'public/rustdoc'), { recursive: true, force: true });
        }

        updateConfig({
          vite: {
            plugins: [
              {
                name: 'ncm-data',
                resolveId(id) {
                  return id in MODULES ? `\0${id}` : undefined;
                },
                load(id) {
                  if (!id.startsWith('\0virtual:ncm/')) {
                    return undefined;
                  }
                  const key = MODULES[id.slice(1)];
                  return `export default ${JSON.stringify(loadNcm()[key])};`;
                },
                configureServer(server) {
                  const docs = join(repo, 'docs');
                  server.watcher.add(docs);
                  server.watcher.on('all', (_event, file) => {
                    if (!file.startsWith(docs) || !file.endsWith('.md')) {
                      return;
                    }
                    delete (globalThis as any)[CACHE];
                    server.restart();
                  });
                },
              },
            ],
          },
        });
      },
      'astro:build:done': ({ dir }) => {
        // Runs after astro-pagefind's build:done hook (integration order), so
        // rustdoc pages are not part of the Pagefind index.
        copyRustdoc(join(fileURLToPath(dir), 'rustdoc'));
      },
    },
  };
}
