/** Bound Stryker runners independently of the host CPU count. */
export function workerCount(githubActions: string | undefined): number {
  return githubActions === "true" ? 2 : 1;
}
