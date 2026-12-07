// Finding and ending processes: the launcher's Stop buttons use it.
import { execSync } from 'node:child_process';

/** Ends a process and everything it started */
export function killPid(pid) {
  try {
    if (process.platform === 'win32') execSync(`taskkill /pid ${pid} /T /F`, { stdio: 'ignore' });
    else process.kill(-pid);
  } catch {
    try {
      process.kill(pid);
    } catch {}
  }
}

/** The processes listening on a port (IPv4 or IPv6) */
export function pidsOnPort(port) {
  try {
    const cmd =
      process.platform === 'win32'
        ? `powershell -NoProfile -Command "(Get-NetTCPConnection -LocalPort ${port} -State Listen -EA 0).OwningProcess"`
        : `lsof -ti tcp:${port} -sTCP:LISTEN`;
    const pids = execSync(cmd, { encoding: 'utf8' }).split(/\s+/).map(Number).filter(Boolean);
    return [...new Set(pids)];
  } catch {
    return [];
  }
}
