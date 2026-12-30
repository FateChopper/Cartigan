//! Listens to the running game for the map on the lower screen.
//!
//! Java has one thread for this and calls
//! [`followOnce`](Java_dev_thor_cartigan_Native_followOnce) again after as many seconds as it
//! returns. The questions never leave the device.

use std::sync::Mutex;

use cartigan_core::live::{Link, PORT, Wish};
use jni::JNIEnv;
use jni::objects::JClass;
use jni::sys::jdouble;

use super::{CORE, guard, lock};

/// The line to RetroArch, and how often another game was asked for.
static LINE: Mutex<(u32, Option<Link>)> = Mutex::new((0, None));

/// Follows this game from now on, or none. Returns whether there is something to follow.
pub(super) fn follow(wish: Option<Wish>) -> bool {
    let link = wish.and_then(|wish| Link::open(wish, PORT).ok());
    let mut line = lock(&LINE);
    *line = (line.0.wrapping_add(1), link);
    line.1.is_some()
}

/// Asks the game once. Returns the seconds until the next time, or -1 when that is over.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_thor_cartigan_Native_followOnce(
    _: JNIEnv,
    _: JClass,
    now: jdouble,
) -> jdouble {
    guard(-1.0, || {
        // Nobody waits for the answer: neither the screens nor whoever asks for another game.
        let (number, link) = {
            let mut line = lock(&LINE);
            (line.0, line.1.take())
        };
        let Some(mut link) = link else { return -1.0 };
        let heard = link.look();
        let wait = link.wait();
        {
            let mut line = lock(&LINE);
            if line.0 != number {
                // Another game took its place meanwhile, and Java calls for that one.
                return -1.0;
            }
            line.1 = Some(link);
        }
        if let Some(core) = CORE.get() {
            lock(&core.app).followed(heard, now);
        }
        wait
    })
}
