# Changes in w5731/smooth

## 0.7.1-fork.2

- Start with Windows now uses a per-user logon task to avoid the delay Windows can apply to startup apps.
- Smooth migrates its enabled startup entry on the first normal run. If Task Scheduler is unavailable, it keeps the original startup entry.

## 0.7.1-fork.1

- This build checks w5731/smooth for future releases.
- Switching apps leaves small floating controls such as the QQ recording timer above the taskbar.
- Smooth retries switching apps when Windows accepts the input but declines the foreground request.
