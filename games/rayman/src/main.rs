//! Rayman Origins (SOJE41) on the engine. Its console libraries are the versions Super Mario
//! Galaxy 2 has, so its addresses were found by comparing the two (tools/find-like.py).

use sb4_host::pad::{Callback, PadLibrary};
use sb4_host::{Code, Port};
use sb4_hw::GuestOs;

sb4_host::os_hooks!(save_context: orig_fn_800968c0, init_context: orig_fn_80096ac0);
sb4_host::pad_hooks!(probe: orig_fn_80051da0, get_info_async: orig_fn_80052120, control_motor: orig_fn_80052340);
sb4_host::speaker_hooks!(
    control: orig_fn_80052ba0,
    is_enabled: orig_fn_80052b50,
    can_send: orig_fn_80054370,
    send: orig_fn_80054400,
    encode: orig_fn_80065e0c,
);

// Galaxy 2's layout (game/app/src/remote.rs), at Rayman's addresses.
// Its controller manager reads a remote only once it has been told of one, through the connect
// callback: on a Wii the system calls it when a remote comes, here its update of each channel
// (800eb3f8, every frame, the channel at the start of its object) tells of it first.
unsafe extern "Rust" {
    safe fn orig_fn_800eb3f8(c: &mut sb4_host::Cpu);
}

#[unsafe(no_mangle)]
pub fn hle_pad_update(c: &mut sb4_host::Cpu) {
    let chan = c.mem.r32(c.r[3]);
    sb4_host::pad::announce_if_present(c, chan);
    orig_fn_800eb3f8(c);
}

static PADS: PadLibrary = PadLibrary {
    kpad_channel0: 0x8071_9010,
    kpad_channel_size: 1672,
    connect_callback: Callback::Kpad(0x63C),
    repeat: 0x5EC,
    status_size: 0xF0,
    wpad_blocks: 0x806e_79b0,
    extension_callback: 0x8E4,
    motor_enabled: Some(0x806a_a998),
    remote_idle: Some(0x806a_adc4),
    nunchuk: true,
    speaker: Some(sb4_host::pad::Speaker { volume: 0x806a_a997 }),
    wheel: false,
};

struct Rayman;

impl Port for Rayman {
    fn title(&self) -> &str {
        "Rayman Origins"
    }

    fn code(&self) -> Code {
        Code {
            game_id: sb4_code::GAME_ID,
            entry_point: sb4_code::ENTRY_POINT,
            functions: &sb4_code::FUNCTIONS,
            code: &sb4_code::CODE,
            noreturn: &sb4_code::NORETURN,
            idle: &sb4_code::IDLE,
            modules: &sb4_code::MODULE_TEXT,
            pokes: &sb4_code::MODULE_POKES,
            intro: &sb4_code::INTRO,
        }
    }

    fn guest_os(&self) -> GuestOs {
        // __OSDispatchInterrupt and the decrementer's callback.
        GuestOs { dispatch_interrupt: 0x8009_b120, decrementer_callback: 0x8009_5520 }
    }

    fn commit(&self) -> Option<&'static str> {
        None
    }

    fn pads(&self) -> Option<&'static PadLibrary> {
        Some(&PADS)
    }
}

fn main() -> std::process::ExitCode {
    sb4_host::run(&Rayman)
}
