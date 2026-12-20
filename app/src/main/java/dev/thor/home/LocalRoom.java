package dev.thor.home;

import android.app.Activity;
import android.app.Dialog;
import android.graphics.drawable.GradientDrawable;
import android.net.nsd.NsdManager;
import android.net.nsd.NsdServiceInfo;
import android.os.Handler;
import android.os.Looper;
import android.view.Gravity;
import android.widget.*;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.SecureRandom;
import java.util.Locale;

/** Opt-in DNS-SD rendezvous. No server, remote commands, or game traffic. */
final class LocalRoom {
    private static final String TYPE="_cartigan._udp.";
    private final Activity host;
    private final NsdManager nsd;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private final SecureRandom random=new SecureRandom();
    private Dialog dialog;
    private LinearLayout body;
    private String game;
    private Runnable launch;
    private Session session;

    LocalRoom(Activity activity){
        host=activity;
        nsd=host.getSystemService(NsdManager.class);
    }

    void show(String title,String system,Runnable action){
        close();
        if(host.isDestroyed()||host.isFinishing())return;
        launch=action;
        game=(system.trim()+"\n"+title.trim()).toLowerCase(Locale.ROOT);
        Dialog d=new Dialog(host,android.R.style.Theme_Material_NoActionBar_Fullscreen);
        dialog=d;
        ScrollView scroll=new ScrollView(host);
        scroll.setFillViewport(true);
        scroll.setBackground(new GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM,
            new int[]{0xff153d40,0xff101932}));
        body=new LinearLayout(host);
        body.setPadding(32,20,32,20);
        body.setOrientation(LinearLayout.VERTICAL);
        body.setGravity(Gravity.CENTER);
        scroll.addView(body);
        d.setContentView(scroll);
        d.setOnKeyListener(new DialogButtons());
        d.setOnDismissListener(x->{if(dialog==d)close();});
        label("CARTIGAN   /   LOCAL PLAY",15);
        label(title+"  ·  "+system,23);
        label("Both players choose the same game on the same Wi-Fi. A temporary discovery tag is visible to nearby devices. No files are shared.",16);
        button(body,"Host a room",()->start(String.format(Locale.ROOT,"%06d",random.nextInt(1000000)),true));
        button(body,"Join with a code",this::keypad);
        button(body,"Cancel",this::close);
        d.getWindow().getDecorView().setSystemUiVisibility(5894);
        d.show();
    }

    private TextView label(String text,int size){
        TextView t=new TextView(host);
        t.setText(text);t.setTextColor(0xffaafbe2);t.setTextSize(size);
        t.setGravity(Gravity.CENTER);t.setPadding(12,8,12,8);
        body.addView(t);
        return t;
    }

    private void button(LinearLayout parent,String text,Runnable action){
        Button b=new Button(host);
        b.setText(text);
        ConsoleDialog.style(b,true);
        b.setOnClickListener(v->action.run());
        int gap=Math.round(3*host.getResources().getDisplayMetrics().density);
        LinearLayout.LayoutParams slot=parent==body ? new LinearLayout.LayoutParams(-1,-2)
                : new LinearLayout.LayoutParams(0,-2,1);
        slot.setMargins(gap,gap,gap,gap);
        parent.addView(b,slot);
    }

    private void keypad(){
        body.removeAllViews();
        TextView digits=label("— — — — — —",28);
        StringBuilder code=new StringBuilder();
        Runnable draw=()->digits.setText(code+"——————".substring(code.length()));
        for(int i=0;i<2;i++){
            LinearLayout row=new LinearLayout(host);body.addView(row,-1,-2);
            for(int n=0;n<5;n++){
                String digit=""+((5*i+n+1)%10);
                button(row,digit,()->{if(code.length()<6)code.append(digit);draw.run();});
            }
        }
        LinearLayout bar=new LinearLayout(host);body.addView(bar,-1,-2);
        button(bar,"Delete",()->{if(code.length()>0)code.setLength(code.length()-1);draw.run();});
        button(bar,"Join",()->{if(code.length()==6)start(code.toString(),false);});
        button(bar,"Cancel",this::close);
    }

    private void start(String code,boolean hosting){
        body.removeAllViews();
        label((hosting?"Host":"Join")+"   /   "+code,28);
        label("Waiting for a matching player…",18);
        label("Both screens must show a match before launching. Then use the emulator’s multiplayer menu.",15);
        button(body,"Cancel",this::close);
        session=new Session(code,hosting);
        session.begin();
    }

    void close(){
        if(session!=null)session.end();
        Dialog d=dialog;dialog=null;launch=null;game=null;body=null;
        if(d!=null&&d.isShowing())d.dismiss();
    }

    private String token(String input){
        try{
            byte[] bytes=MessageDigest.getInstance("SHA-256").digest(input.getBytes(StandardCharsets.UTF_8));
            StringBuilder out=new StringBuilder();
            for(int i=0;i<10;i++)out.append(String.format(Locale.ROOT,"%02x",bytes[i]&255));
            return out.toString();
        }catch(java.security.NoSuchAlgorithmException impossible){throw new AssertionError(impossible);}
    }

    private final class Session implements NsdManager.DiscoveryListener,NsdManager.RegistrationListener {
        final boolean hosting;
        final String prefix;
        String nonce;
        boolean registered,discovering,ready;
        final Runnable timeout=()->fail("Room expired. Check your code, game title and local network.");
        Session(String code,boolean hosting){
            this.hosting=hosting;
            prefix=token(code+"\n"+game);
        }
        void begin(){
            ui.postDelayed(timeout,120000);
            try{
                nsd.discoverServices(TYPE,NsdManager.PROTOCOL_DNS_SD,this);
                discovering=true;
                if(hosting)advertise(token(Long.toString(random.nextLong())));
            }catch(RuntimeException denied){unavailable();}
        }
        void advertise(String id){
            nonce=id;
            NsdServiceInfo info=new NsdServiceInfo();
            info.setServiceType(TYPE);
            info.setServiceName((hosting?"H":"J")+prefix+"-"+nonce);
            // DNS-SD requires a positive port. Cartigan never binds or contacts it.
            info.setPort(49152);
            try{
                nsd.registerService(info,NsdManager.PROTOCOL_DNS_SD,this);
                registered=true;
            }catch(RuntimeException denied){unavailable();}
        }
        void match(){
            if(session!=this||ready)return;
            ready=true;
            body.removeAllViews();
            label("Game titles match",25);
            label("Check that both screens are ready and both copies have the same region and version. After launch, connect through the emulator.",16);
            button(body,"Launch game",()->{Runnable callback=launch;close();if(callback!=null)callback.run();});
            button(body,"Cancel",LocalRoom.this::close);
        }
        void end(){
            if(session!=this)return;
            session=null;
            ui.removeCallbacks(timeout);
            if(discovering)try{nsd.stopServiceDiscovery(this);}catch(RuntimeException ignored){}
            if(registered)try{nsd.unregisterService(this);}catch(RuntimeException ignored){}
        }
        void fail(String message){
            if(session!=this)return;
            end();
            body.removeAllViews();label(message,18);button(body,"Close",LocalRoom.this::close);
        }
        void unavailable(){fail("Local discovery unavailable. Check Wi-Fi and nearby device permissions.");}
        @Override public void onServiceFound(NsdServiceInfo info){
            String name=info.getServiceName();
            ui.post(()->{
                if(session!=this||ready||name==null)return;
                if(hosting){
                    if(name.equals("J"+prefix+"-"+nonce))match();
                }else if(nonce==null&&name.matches("H"+prefix+"-[0-9a-f]{20}")){
                    advertise(name.substring(22));
                }
            });
        }
        @Override public void onServiceRegistered(NsdServiceInfo info){
            ui.post(()->{
                if(session!=this){try{nsd.unregisterService(this);}catch(RuntimeException ignored){}return;}
                if(!info.getServiceName().equals((hosting?"H":"J")+prefix+"-"+nonce)){
                    fail("Another player already joined. Host a new room.");return;
                }
                if(!hosting)match();
            });
        }
        @Override public void onRegistrationFailed(NsdServiceInfo s,int e){ui.post(this::unavailable);}
        @Override public void onStartDiscoveryFailed(String t,int e){ui.post(this::unavailable);}
        @Override public void onDiscoveryStarted(String t){
            ui.post(()->{if(session!=this)try{nsd.stopServiceDiscovery(this);}catch(RuntimeException ignored){}});
        }
        @Override public void onDiscoveryStopped(String t){}
        @Override public void onStopDiscoveryFailed(String t,int e){}
        @Override public void onServiceLost(NsdServiceInfo s){}
        @Override public void onUnregistrationFailed(NsdServiceInfo s,int e){}
        @Override public void onServiceUnregistered(NsdServiceInfo s){}
    }
}
