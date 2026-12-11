const base = import.meta.env.BASE_URL.replace(/\/$/, '');

/** Prefix a site path with the configured deployment base. */
export function url(path: string): string {
  const normal = path.startsWith('/') ? path : `/${path}`;
  return `${base}${normal}`;
}
