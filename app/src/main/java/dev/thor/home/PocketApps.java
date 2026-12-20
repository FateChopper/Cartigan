package dev.thor.home;

import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageManager;
import android.content.pm.ResolveInfo;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.drawable.Drawable;
import java.text.Collator;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;

/** Worker-thread catalogue. Only platform-discovered launcher components are eligible. */
final class PocketApps {
    final Context context;
    private final PackageManager pm;
    PocketApps(Context context) {
        this.context=context.getApplicationContext();
        pm=this.context.getPackageManager();
    }
    static final class Entry {
        final ComponentName component;
        final String title, terms;

        Entry(ComponentName component, String title) {
            this.component = component;
            this.title = title;
            terms = PocketQuery.fold(title + " " + component.getPackageName());
        }
    }
    private static Intent launcher(){
        return new Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER);
    }
    // Shared by the native drawer and the launcher's emulator catalogue.
    static boolean available(Context context, ActivityInfo a) {
        if (a==null || !a.exported || !a.enabled || a.name==null || a.packageName==null
                || a.packageName.equals(context.getPackageName())) return false;
        ApplicationInfo app=a.applicationInfo;
        if (app==null || !app.enabled || (app.flags & ApplicationInfo.FLAG_SUSPENDED)!=0) return false;
        return a.permission==null || a.permission.isEmpty()
                || context.checkSelfPermission(a.permission)==PackageManager.PERMISSION_GRANTED;
    }
    private ComponentName eligible(ResolveInfo info){
        ActivityInfo a=info==null?null:info.activityInfo;
        return available(context,a) ? new ComponentName(a.packageName,a.name) : null;
    }
    List<Entry> list(){
        List<Entry> entries=new ArrayList<>();
        HashSet<ComponentName> seen=new HashSet<>();
        for(ResolveInfo info:pm.queryIntentActivities(launcher(),0)){
            if(Thread.currentThread().isInterrupted())break;
            ComponentName name=eligible(info);
            if(name==null||!seen.add(name))continue;
            String title=name.getPackageName();
            try{
                CharSequence label=info.loadLabel(pm);
                if(label!=null&&!label.toString().trim().isEmpty())title=label.toString().trim();
            }catch(RuntimeException unavailable){ /* Package changed during lookup. */ }
            entries.add(new Entry(name,title));
        }
        Collator order=Collator.getInstance();
        entries.sort((a,b)->order.compare(a.title,b.title));
        return entries;
    }
    Intent resolve(Entry entry){
        Intent filter=launcher().setPackage(entry.component.getPackageName());
        for(ResolveInfo info:pm.queryIntentActivities(filter,0)){
            if(entry.component.equals(eligible(info)))
                return Intent.makeMainActivity(entry.component).addFlags(
                    Intent.FLAG_ACTIVITY_NEW_TASK|Intent.FLAG_ACTIVITY_RESET_TASK_IF_NEEDED);
        }
        return null;
    }
    Bitmap icon(Entry entry,int size){
        try{
            Drawable icon=pm.getActivityIcon(entry.component);
            Bitmap result=Bitmap.createBitmap(size,size,Bitmap.Config.ARGB_8888);
            icon.setBounds(0,0,size,size);
            icon.draw(new Canvas(result));
            return result;
        }catch(PackageManager.NameNotFoundException|RuntimeException unavailable){return null;}
    }
}
