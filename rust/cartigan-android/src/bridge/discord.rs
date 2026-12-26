//! Shows the game on Discord, through Discord's own kit.
//!
//! The kit isn't open source, so it is no part of this repository. `build.sh` adds it to the app if
//! it gets one. Java loads it first, and here its functions are looked up by name. Everything but
//! the last function runs on one thread, in a process that only does this.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr::null_mut;
use std::sync::Mutex;
use std::sync::atomic::{AtomicI32, Ordering};

use jni::JNIEnv;
use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jint, jlong};

use super::draw::log;
use super::{CORE, guard, lock, text};

/// Cartigan's number at Discord. It is public.
const CARTIGAN: u64 = 1586077316033937451;
/// Friends read the name of the game in their list, not the name of Cartigan.
const NAME_IS_DETAILS: c_int = 2;
const PLAYING: c_int = 0;

unsafe extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
}

/// Every object of the kit is one pointer.
#[repr(C)]
struct Object(*mut c_void);

#[repr(C)]
struct Text {
    start: *const u8,
    length: usize,
}

impl Text {
    fn of(text: &str) -> Self {
        Self { start: text.as_ptr(), length: text.len() }
    }
}

type Free = Option<unsafe extern "C" fn(*mut c_void)>;
type Told = unsafe extern "C" fn(*mut Object, *mut c_void);

macro_rules! kit {
    ($($field:ident = $name:literal: fn($($kind:ty),*) $(-> $out:ty)?;)*) => {
        /// The functions that Cartigan needs, as `cdiscord.h` declares them.
        #[derive(Clone, Copy)]
        struct Kit {
            $($field: unsafe extern "C" fn($($kind),*) $(-> $out)?,)*
        }

        impl Kit {
            /// Nothing if the kit isn't in this build, or if one function is missing.
            fn load() -> Option<Self> {
                const NOW: c_int = 2;
                // SAFETY: the names end in a zero. Java loaded the library before, so this only
                // finds it.
                let library = unsafe { dlopen(c"libdiscord_partner_sdk.so".as_ptr(), NOW) };
                if library.is_null() {
                    return None;
                }
                let find = |name: &CStr| {
                    // SAFETY: the library stays loaded until the app ends.
                    let place = unsafe { dlsym(library, name.as_ptr()) };
                    (!place.is_null()).then_some(place)
                };
                Some(Self {
                    // SAFETY: a function with this name has the type above.
                    $($field: unsafe {
                        std::mem::transmute::<
                            *mut c_void,
                            unsafe extern "C" fn($($kind),*) $(-> $out)?,
                        >(find($name)?)
                    },)*
                })
            }
        }
    };
}

kit! {
    client_init = c"Discord_Client_Init": fn(*mut Object);
    client_drop = c"Discord_Client_Drop": fn(*mut Object);
    client_set_id = c"Discord_Client_SetApplicationId": fn(*mut Object, u64);
    client_show = c"Discord_Client_UpdateRichPresence": fn(*mut Object, *mut Object, Told, Free, *mut c_void);
    client_clear = c"Discord_Client_ClearRichPresence": fn(*mut Object);
    activity_init = c"Discord_Activity_Init": fn(*mut Object);
    activity_drop = c"Discord_Activity_Drop": fn(*mut Object);
    activity_set_type = c"Discord_Activity_SetType": fn(*mut Object, c_int);
    activity_set_line = c"Discord_Activity_SetStatusDisplayType": fn(*mut Object, *const c_int);
    activity_set_details = c"Discord_Activity_SetDetails": fn(*mut Object, *const Text);
    activity_set_state = c"Discord_Activity_SetState": fn(*mut Object, *const Text);
    activity_set_times = c"Discord_Activity_SetTimestamps": fn(*mut Object, *mut Object);
    times_init = c"Discord_ActivityTimestamps_Init": fn(*mut Object);
    times_drop = c"Discord_ActivityTimestamps_Drop": fn(*mut Object);
    times_set_start = c"Discord_ActivityTimestamps_SetStart": fn(*mut Object, u64);
    result_good = c"Discord_ClientResult_Successful": fn(*mut Object) -> bool;
    result_kind = c"Discord_ClientResult_Type": fn(*mut Object) -> c_int;
    result_drop = c"Discord_ClientResult_Drop": fn(*mut Object);
    run_callbacks = c"Discord_RunCallbacks": fn();
}

/// The connection to the Discord app.
struct Line {
    kit: Kit,
    client: Object,
}

// SAFETY: only Java's one thread for Discord ever opens the lock below.
unsafe impl Send for Line {}

static LINE: Mutex<Option<Line>> = Mutex::new(None);
/// 1 if the Discord app took the game, 2 if it refused, and 0 once Java knows.
static ANSWER: AtomicI32 = AtomicI32::new(0);

impl Line {
    fn open() -> Option<Self> {
        let kit = Kit::load()?;
        let mut client = Object(null_mut());
        // SAFETY: `client` is empty and stays at one place during the calls.
        unsafe {
            (kit.client_init)(&raw mut client);
            (kit.client_set_id)(&raw mut client, CARTIGAN);
        }
        Some(Self { kit, client })
    }

    fn show(&mut self, game: &str, system: &str, start: u64) {
        let kit = self.kit;
        let (mut activity, mut times) = (Object(null_mut()), Object(null_mut()));
        let (game, system, in_list) = (Text::of(game), Text::of(system), NAME_IS_DETAILS);
        // SAFETY: the kit copies what it gets, and drops nothing of ours. Both objects are made
        // before their first use and dropped once.
        unsafe {
            (kit.activity_init)(&raw mut activity);
            (kit.times_init)(&raw mut times);
            (kit.activity_set_type)(&raw mut activity, PLAYING);
            (kit.activity_set_line)(&raw mut activity, &raw const in_list);
            (kit.activity_set_details)(&raw mut activity, &raw const game);
            (kit.activity_set_state)(&raw mut activity, &raw const system);
            (kit.times_set_start)(&raw mut times, start);
            (kit.activity_set_times)(&raw mut activity, &raw mut times);
            (kit.client_show)(&raw mut self.client, &raw mut activity, told, None, null_mut());
            (kit.times_drop)(&raw mut times);
            (kit.activity_drop)(&raw mut activity);
        }
    }
}

impl Drop for Line {
    fn drop(&mut self) {
        // SAFETY: the client was made in `open`, and nothing uses it after this.
        unsafe { (self.kit.client_drop)(&raw mut self.client) };
    }
}

/// The Discord app answered. The kit calls this from `run_callbacks`, on the same thread.
unsafe extern "C" fn told(result: *mut Object, _: *mut c_void) {
    guard((), || {
        // The lock on `LINE` is taken while this runs, so the functions are looked up again.
        let Some(kit) = Kit::load() else { return };
        // SAFETY: the result belongs to this function now, and is dropped once.
        let (good, kind) = unsafe {
            let told = ((kit.result_good)(result), (kit.result_kind)(result));
            (kit.result_drop)(result);
            told
        };
        if !good {
            log(&format!("Discord said no: {kind}"));
        }
        ANSWER.store(if good { 1 } else { 2 }, Ordering::Relaxed);
    });
}

/// Shows a game. `start` counts in milliseconds since 1970. Returns whether the kit is there.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_presence(
    mut env: JNIEnv,
    _: JClass,
    game: JString,
    system: JString,
    start: jlong,
) -> jboolean {
    guard(0, || {
        let (game, system) = (text(&mut env, &game), text(&mut env, &system));
        let mut line = lock(&LINE);
        if line.is_none() {
            *line = Line::open();
        }
        let Some(line) = line.as_mut() else { return 0 };
        line.show(&game, &system, start.unsigned_abs());
        1
    })
}

/// Takes the game away. The connection stays until [`Java_dev_thor_cartigan_Native_presenceClosed`].
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_presenceOver(_: JNIEnv, _: JClass) {
    guard((), || {
        if let Some(line) = lock(&LINE).as_mut() {
            // SAFETY: the client lives.
            unsafe { (line.kit.client_clear)(&raw mut line.client) };
        }
    });
}

/// Lets the kit work on its messages. Returns the answer that came in.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_presenceTick(_: JNIEnv, _: JClass) -> jint {
    guard(0, || {
        if let Some(line) = lock(&LINE).as_ref() {
            // SAFETY: called on the thread that made the client.
            unsafe { (line.kit.run_callbacks)() };
        }
        ANSWER.swap(0, Ordering::Relaxed)
    })
}

/// Ends the connection.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_presenceClosed(_: JNIEnv, _: JClass) {
    guard((), || drop(lock(&LINE).take()));
}

/// How it went. This one runs in Cartigan's own process.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_presenceTold(
    _: JNIEnv,
    _: JClass,
    worked: jboolean,
) {
    guard((), || {
        if let Some(core) = CORE.get() {
            lock(&core.app).presence_told(worked != 0);
        }
    });
}
