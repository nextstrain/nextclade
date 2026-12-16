/** Version and build details of this app, from the environment of the build */
export interface VersionInfo {
  version: string
  commit?: string
  build?: string
  branch?: string
}

/** Return the version and build details of this app; a detail that the build did not set is undefined */
export function getVersionInfo(): VersionInfo {
  const COMMIT_HASH = process.env.COMMIT_HASH ?? ''
  const BUILD_NUMBER = process.env.BUILD_NUMBER ?? ''
  const BRANCH_NAME = process.env.BRANCH_NAME ?? ''
  return {
    version: process.env.PACKAGE_VERSION ?? '',
    commit: COMMIT_HASH.length >= 7 ? COMMIT_HASH : undefined,
    build: BUILD_NUMBER.length > 0 ? BUILD_NUMBER : undefined,
    branch: BRANCH_NAME.length > 0 ? BRANCH_NAME : undefined,
  }
}

/** Return the version with its build details as one line, for bug reports and error messages */
export function getVersionString() {
  const { version, commit, build, branch } = getVersionInfo()

  const meta = [
    commit && `commit: ${shortCommitHash(commit)}`,
    build && `build: ${build}`,
    branch && `branch: ${branch}`,
  ].filter(Boolean)

  if (meta.length > 0) {
    return `version ${version} (${meta.join(', ')})`
  }
  return version
}

/** Return the abbreviated commit hash that GitHub shows */
export function shortCommitHash(commit: string) {
  return commit.slice(0, 7)
}
