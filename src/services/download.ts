/** Longest time a browser needs to start a download, after which its address is released. */
const RELEASE_AFTER_MS = 10_000;

/** Offers a text as a download, with a name every file system accepts. */
export function downloadText(name: string, content: string, type: string): void {
  const url = URL.createObjectURL(new Blob([content], { type }));
  const link = document.createElement('a');
  link.href = url;
  link.download = name.replace(/[\\/:*?"<>|]/g, '_');
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), RELEASE_AFTER_MS);
}
