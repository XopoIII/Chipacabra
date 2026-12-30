/** Whether the webview runs on a Linux desktop. */
export function isLinuxPlatform(): boolean {
  if (typeof navigator === "undefined") {
    return false;
  }
  return /Linux/iu.test(navigator.platform || navigator.userAgent || "");
}
