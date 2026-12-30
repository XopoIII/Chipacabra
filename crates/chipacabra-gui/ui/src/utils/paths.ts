/** Normalizes a filesystem path for conservative overlap checks. */
export function normalizeFsPath(path: string): string {
  let text = path.replaceAll("\\", "/").replaceAll(/\/{2,}/gu, "/");
  while (text.length > 1 && text.endsWith("/")) text = text.slice(0, -1);
  return text.toLowerCase();
}

/** Whether two paths are equal or one contains the other. */
export function pathOverlaps(left: string, right: string): boolean {
  if (!left || !right) return false;
  const first = normalizeFsPath(left);
  const second = normalizeFsPath(right);
  return first === second || first.startsWith(`${second}/`) || second.startsWith(`${first}/`);
}

export function compactPath(path: string): string {
  return path.replace(/^\/Users\/[^/]+/u, "~").replace(/^[A-Za-z]:\\Users\\[^\\]+/u, "~");
}
