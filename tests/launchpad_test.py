"""Compile the unmodified C14 LaunchGate with a JDK-only model checker.
Run from any directory with Python 3 and JDK 17 on PATH. No Android SDK or ADB.
Every sequence of zero through eight mutating calls is exercised. canOpen and
busy are checked before each call and after each prefix, including duplicates.
This does not exercise Android activity callbacks, timers or actual launch.
"""
import argparse
import hashlib
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

BASE = Path(__file__).resolve().parents[1]
PROJECT = BASE if (BASE / "app/src/main").is_dir() else BASE / "c14"
DEFAULT = PROJECT / "app/src/main/java/dev/thor/home/LaunchGate.java"
MODEL = """
package dev.thor.home;

public final class GateCheck {
    enum Event { REVEAL, FINISH, LOST, ROUTED, RETURNED, CLOSE }
    enum State { WAITING, FALLBACK, READY, RECOVERY, CLOSED }
    static final Event[] alphabet = Event.values();
    static final int depth = 8;
    static final Event[] history = new Event[depth];
    static long prefixes;
    static final boolean[][][] covered = new boolean[State.values().length][2][alphabet.length];

    static void verify(boolean actual, boolean want, int count, String operation) {
        if(actual == want) return;
        String steps=java.util.Arrays.toString(java.util.Arrays.copyOf(history,count));
        throw new AssertionError(steps+" "+operation+" expected "+want+" got "+actual);
    }
    static boolean open(State s, boolean pending) {
        return !pending && (s==State.FALLBACK || s==State.RECOVERY);
    }
    static void observe(LaunchGate gate, State s, boolean pending, int count) {
        for (int i=0; i<2; i++) {
            verify(gate.canOpen(),open(s,pending),count,"canOpen()");
            verify(gate.busy(),pending,count,"busy()");
        }
    }
    static void run(int length) {
        LaunchGate gate = new LaunchGate();
        State s = State.WAITING;
        boolean pending = false;
        observe(gate,s,pending,0);
        for(int i=0; i<length; i++) {
            Event event = history[i];
            covered[s.ordinal()][pending?1:0][event.ordinal()] = true;
            boolean accept;
            switch(event) {
                case REVEAL -> {
                    accept = s == State.WAITING;
                    verify(gate.reveal(),accept,i+1,"reveal()");
                    if(accept) s=State.FALLBACK;
                }
                case FINISH -> {
                    accept = s==State.WAITING || s==State.FALLBACK;
                    verify(gate.finish(),accept,i+1,"finish()");
                    if(accept) s=State.READY;
                }
                case LOST -> {
                    accept = s!=State.CLOSED && s!=State.RECOVERY;
                    verify(gate.lost(),accept,i+1,"lost()");
                    if(accept) s=State.RECOVERY;
                }
                case ROUTED -> {
                    accept = open(s,pending);
                    verify(gate.routed(),accept,i+1,"routed()");
                    if(accept) pending=true;
                }
                case RETURNED -> {
                    gate.returned();
                    pending=false;
                }
                case CLOSE -> {
                    gate.close();
                    s=State.CLOSED;
                    pending=false;
                }
            }
            observe(gate,s,pending,i+1);
        }
        prefixes++;
    }
    static void search(int n) {
        run(n);
        if(n==depth) return;
        for(Event e:alphabet) {
            history[n]=e;
            search(n+1);
        }
    }
    public static void main(String[] args) {
        search(0);
        int edges=0;
        for(boolean[][] state:covered)
            for(boolean[] actions:state)
                for(boolean seen:actions) if(seen) edges++;
        if(edges!=48 || prefixes!=2015539L) throw new AssertionError("Coverage "+edges+" "+prefixes);
        System.out.println("PASS LaunchGate: "+prefixes+" sequences through "+depth+
            " events, "+edges+" reachable state/event pairs, repeated canOpen and busy checks");
    }
}
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", nargs="?", type=Path, default=DEFAULT)
    source = parser.parse_args().source
    data = source.read_bytes()
    print("LaunchGate.java SHA-256", hashlib.sha256(data).hexdigest(), flush=True)
    with TemporaryDirectory(prefix="launchgate-") as tmp:
        folder = Path(tmp)
        (folder/"LaunchGate.java").write_bytes(data)
        (folder/"GateCheck.java").write_text(MODEL)
        subprocess.run(["javac", "--release", "17", "-d", ".", "LaunchGate.java", "GateCheck.java"],
                       cwd=folder, check=True)
        subprocess.run(["java", "-Xmx96m", "-ea", "-cp", ".", "dev.thor.home.GateCheck"],
                       cwd=folder, check=True)


if __name__ == "__main__":
    main()
