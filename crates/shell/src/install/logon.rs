//! Explorer can defer Run entries until the desktop is idle. A logon trigger starts
//! the bar in the signed-in user's session as soon as that session is available.
use super::{wrong, Done};
use smooth_platform::util;
use std::path::{Path, PathBuf};
use windows::core::{Interface, Result, BSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, VARIANT_FALSE};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::TaskScheduler::*;
use windows::Win32::System::Variant::VARIANT;

pub struct Logon {
    service: ITaskService,
    folder: ITaskFolder,
    user: BSTR,
    name: BSTR,
}

impl Logon {
    pub fn connect() -> Result<Self> {
        let sid = util::own_sid().ok_or_else(|| wrong("Cannot identify the current Windows user"))?;
        let empty = VARIANT::default();
        unsafe {
            let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
            service.Connect(&empty, &empty, &empty, &empty)?;
            let folder = service.GetFolder(&BSTR::from("\\"))?;
            Ok(Self { service, folder, user: BSTR::from(&sid), name: BSTR::from(format!("Smooth - {sid}")) })
        }
    }

    pub fn current(&self) -> Result<Option<(PathBuf, bool)>> {
        unsafe {
            let task = match self.folder.GetTask(&self.name) {
                Err(e) if e.code() == ERROR_FILE_NOT_FOUND.to_hresult() => return Ok(None),
                result => result?,
            };
            let action: IExecAction = task.Definition()?.Actions()?.get_Item(1)?.cast()?;
            let mut path = BSTR::new();
            action.Path(&mut path)?;
            Ok(Some((PathBuf::from(path.to_string()), task.Enabled()?.as_bool())))
        }
    }

    pub fn register(&self, path: &Path, enabled: bool) -> Done {
        let empty = VARIANT::default();
        unsafe {
            let task = self.service.NewTask(0)?;
            let principal = task.Principal()?;
            principal.SetUserId(&self.user)?;
            principal.SetLogonType(TASK_LOGON_INTERACTIVE_TOKEN)?;
            principal.SetRunLevel(TASK_RUNLEVEL_LUA)?;
            let trigger: ILogonTrigger = task.Triggers()?.Create(TASK_TRIGGER_LOGON)?.cast()?;
            trigger.SetUserId(&self.user)?;
            let action: IExecAction = task.Actions()?.Create(TASK_ACTION_EXEC)?.cast()?;
            action.SetPath(&BSTR::from(path.to_string_lossy().as_ref()))?;
            action.SetArguments(&BSTR::from("--autostart"))?;

            // The defaults stop a task on battery or after three days, and run it at low priority.
            let settings = task.Settings()?;
            settings.SetEnabled(enabled.into())?;
            settings.SetDisallowStartIfOnBatteries(VARIANT_FALSE)?;
            settings.SetStopIfGoingOnBatteries(VARIANT_FALSE)?;
            settings.SetExecutionTimeLimit(&BSTR::from("PT0S"))?;
            settings.SetPriority(4)?;
            self.folder.RegisterTaskDefinition(&self.name, &task, TASK_CREATE_OR_UPDATE.0, &VARIANT::from(self.user.clone()), &empty, TASK_LOGON_INTERACTIVE_TOKEN, &empty)?;
        }
        Ok(())
    }

    pub fn remove(&self) -> Done {
        match unsafe { self.folder.DeleteTask(&self.name, 0) } {
            Err(e) if e.code() == ERROR_FILE_NOT_FOUND.to_hresult() => Ok(()),
            result => result,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

    #[test]
    fn the_logon_task_belongs_to_one_user_and_survives_unplugging() -> Done {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
        let mut logon = Logon::connect()?;
        logon.name = BSTR::from(format!("Smooth test - {}", std::process::id()));
        let path = std::env::current_exe().unwrap();
        assert!(logon.current()?.is_none());
        logon.register(&path, false)?;
        let current = logon.current();
        let definition = unsafe { logon.folder.GetTask(&logon.name).and_then(|task| task.Definition()) };
        logon.remove()?;
        assert_eq!(current?, Some((path, false)));
        assert!(logon.current()?.is_none());
        unsafe {
            let task = definition?;
            let trigger: ILogonTrigger = task.Triggers()?.get_Item(1)?.cast()?;
            let mut user = BSTR::new();
            trigger.UserId(&mut user)?;
            assert!(!user.is_empty());
            let mut level = TASK_RUNLEVEL_HIGHEST;
            task.Principal()?.RunLevel(&mut level)?;
            assert_eq!(level, TASK_RUNLEVEL_LUA);
            let mut delay = BSTR::new();
            trigger.Delay(&mut delay)?;
            assert!(delay.is_empty() || delay == "PT0S");
            let settings = task.Settings()?;
            let mut flag = VARIANT_FALSE;
            settings.DisallowStartIfOnBatteries(&mut flag)?;
            assert!(!flag.as_bool());
            settings.StopIfGoingOnBatteries(&mut flag)?;
            assert!(!flag.as_bool());
            let mut limit = BSTR::new();
            settings.ExecutionTimeLimit(&mut limit)?;
            assert_eq!(limit.to_string(), "PT0S");
        }
        Ok(())
    }
}
