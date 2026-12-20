"""Verify the pause gate on a real Java worker with no Android data or network."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

src = Path(__file__).resolve().parents[1] / "app/src/main/java/dev/thor/home/ScrapeRun.java"
code = r"""
import java.util.concurrent.*;
class RunTest {
    public static void main(String[] args) throws Exception {
        for(String order:new String[]{"grs","gsr","rsg","rgs","srg","sgr"}) assert ScrapeRun.order(order).equals(order);
        for(String order:new String[]{"ssg","ggg","rs","srgt","srk",null}) assert ScrapeRun.order(order).equals("grs");
        ScrapeRun job=new ScrapeRun();
        ExecutorService worker=Executors.newSingleThreadExecutor();
        try {
            job.foreground(false);
            job.begin(2,9,"By title");
            Future<Boolean> item=worker.submit(()->job.proceed(2));
            job.pause(2,true);
            job.foreground(true);
            try {item.get(100,TimeUnit.MILLISECONDS);throw new AssertionError();} catch(TimeoutException expected){}
            job.pause(1,false);
            assert !item.isDone();
            job.pause(2,false);
            assert item.get(1,TimeUnit.SECONDS);
            assert job.update(2,3,1,100);
            assert !job.update(2,4,2,200);
            assert job.snapshot().contains("\t4\t9\t2\t");
            assert !job.update(1,6,3,500);
            assert job.finish(1,"stale").isEmpty();
            job.foreground(false);
            Future<Boolean> waiting=worker.submit(()->job.proceed(2));
            job.stop();
            job.begin(3,4,"By system");
            assert !waiting.get(1,TimeUnit.SECONDS);
            assert !job.proceed(2);
            job.foreground(true);
            assert job.update(3,4,2,300);
            assert job.finish(3,"ready").equals("3\tdone\t4\t4\t2\tBy system\tready");
            assert job.snapshot().isEmpty();
        } finally { worker.shutdownNow(); }
        System.out.println("PASS pause, resume, stale cancellation, rate-limited reporting and source validation");
    }
}
"""
with TemporaryDirectory() as temp:
    test = Path(temp, "RunTest.java")
    test.write_text(code + src.read_text().split("package dev.thor.home;", 1)[1])
    subprocess.run(["java","-ea","--source","17",test],check=True,timeout=20)
