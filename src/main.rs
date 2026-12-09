#![cfg(windows)]

use std::process;

type NTSTATUS = i32;

#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtQueryTimerResolution(
        MaximumResolution: *mut u32,
        MinimumResolution: *mut u32,
        CurrentResolution: *mut u32,
    ) -> NTSTATUS;
}

#[derive(Debug)]
#[allow(non_snake_case)]
struct TimerResolution {
    Maximum: u32,
    Minimum: u32,
    Current: u32,
}

macro_rules! display_fields {
  ($obj:expr, $($field:ident),+ $(,)?) => {
    $(println!("{} timer interval: {:.3} ms",
      stringify!($field), TimerResolution::to_ms($obj.$field)
    );)+
  };
}

impl TimerResolution {
    #[allow(non_snake_case)]
    fn query() -> Result<Self, NTSTATUS> {
        let mut Maximum = 0u32;
        let mut Minimum = 0u32;
        let mut Current = 0u32;

        let status = unsafe { NtQueryTimerResolution(&mut Maximum, &mut Minimum, &mut Current) };

        if status < 0 {
            return Err(status);
        }

        Ok(Self {
            Maximum,
            Minimum,
            Current,
        })
    }

    fn to_ms(value: u32) -> f64 {
        value as f64 / 10_000.0
    }

    fn display(&self) {
        display_fields!(self, Maximum, Minimum, Current);
    }
}

fn main() {
    match TimerResolution::query() {
        Ok(resolution) => resolution.display(),
        Err(status) => {
            eprintln!("NtQueryTimerResolution failed: 0x{:08X}", status as u32);
            process::exit(1);
        }
    }
}
