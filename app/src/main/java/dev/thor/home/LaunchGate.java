package dev.thor.home;

/** UI-thread state for startup and renderer recovery. One per Activity instance. */
final class LaunchGate {
    private enum State { STARTING, SLOW, READY, RECOVERY, CLOSED }
    private State state=State.STARTING;
    private boolean away;
    boolean reveal(){
        if(state!=State.STARTING)return false;
        state=State.SLOW;
        return true;
    }
    boolean finish(){
        if(state!=State.STARTING && state!=State.SLOW)return false;
        state=State.READY;
        return true;
    }
    boolean lost(){
        if(state==State.CLOSED||state==State.RECOVERY)return false;
        state=State.RECOVERY;
        return true;
    }
    boolean canOpen(){return !away&&(state==State.SLOW||state==State.RECOVERY);}
    boolean busy(){return away;}
    boolean routed(){
        if(!canOpen())return false;
        away=true;
        return true;
    }
    void returned(){away=false;}
    void close(){state=State.CLOSED;away=false;}
}
