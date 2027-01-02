# Changes in w5731/smooth

## 0.7.2-fork.2

- 修复托盘图标反复消失、任务栏跟着跳动的问题。Smooth 重新接管托盘时只找回缺失或停在透明帧的图标。
- 修复托盘拖放。拖到折叠箭头或折叠面板空白处即可取消固定，拖回任务栏托盘区可重新固定和排序。

## 0.7.2-fork.1

- 同步上游 0.7.2，修复点击任务栏或使用 Alt+Tab 后图标亮起、目标窗口仍被遮挡的问题。
- 开机时如果显卡尚未就绪，Smooth 会重试初始化。保留当前用户登录自启和 QQ 录屏悬浮条避让。
- 修复中文输入时搜索失效、托盘图标消失等问题。更新交接失败时会恢复旧版本。

## 0.7.1-fork.2

- Start with Windows now uses a per-user logon task to avoid the delay Windows can apply to startup apps.
- Smooth migrates its enabled startup entry on the first normal run. If Task Scheduler is unavailable, it keeps the original startup entry.

## 0.7.1-fork.1

- This build checks w5731/smooth for future releases.
- Switching apps leaves small floating controls such as the QQ recording timer above the taskbar.
- Smooth retries switching apps when Windows accepts the input but declines the foreground request.
