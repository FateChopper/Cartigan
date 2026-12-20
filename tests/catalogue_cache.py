"""Test the production catalogue cache in an isolated app directory with JDK 17."""
from pathlib import Path
import subprocess
import tempfile

here = Path(__file__).resolve()
source = here.parents[1] / 'app/src/main/java/dev/thor/home/CatalogueCache.java'
if not source.exists():
    source = here.with_name('CatalogueCache.java')
test = """
package dev.thor.home;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import static dev.thor.home.CatalogueCache.*;

public class CatalogueTest {
    public static void main(String[] args) throws Exception {
        File root = new File("app-cache");
        File folder = new File(root, "cartigan-catalogues-v1");
        File console = new File(folder, "4-names.bin");
        byte[] one = {9, 17}, two = {7, 5, 3};
        assert read(root, 4, false) == null;
        save(root, 4, false, one);
        save(root, 4, true, two);
        save(root, 12, false, two);
        assert Arrays.equals(read(root, 4, false), one);
        assert Arrays.equals(read(root, 4, true), two);
        assert Arrays.equals(read(root, 12, false), two);
        assert read(root, 12, true) == null;
        save(null, 4, true, two);
        save(root, -1, true, two);
        save(root, 0, true, two);
        save(root, 4, false, null);
        save(root, 4, false, new byte[0]);
        save(root, 4, false, new byte[8388609]);
        assert read(null, 4, false) == null && read(root, 0, true) == null;
        assert folder.list().length == 3 && Arrays.equals(read(root, 4, false), one);
        long now = System.currentTimeMillis();
        assert console.setLastModified(now - 23L*60*60*1000);
        long original = console.lastModified();
        byte[] clone = read(root, 4, false);
        clone[0] = 0;
        assert Arrays.equals(read(root, 4, false), one) && console.lastModified() == original;
        assert console.setLastModified(now - 86410000L) && read(root, 4, false) == null;
        assert console.setLastModified(now + 3600000L) && read(root, 4, false) == null;

        File pending = new File(folder, "pending-1.tmp");
        Files.write(pending.toPath(), one);
        save(root, 4, false, two);
        assert !pending.exists() && Arrays.equals(read(root, 4, false), two);
        // An open descriptor sees one complete old file across replacement.
        try (InputStream old = new FileInputStream(console)) {
            save(root, 4, false, one);
            assert Arrays.equals(old.readAllBytes(), two);
            assert Arrays.equals(read(root, 4, false), one);
        }
        try (RandomAccessFile data = new RandomAccessFile(console, "rw")) {
            data.setLength(0);
            assert read(root, 4, false) == null;
            data.setLength(8388609);
            assert read(root, 4, false) == null;
        }
        save(console, 4, false, two);
        assert read(console, 4, false) == null;
        File unrelated = new File(root, "unrelated.bin");
        Files.write(unrelated.toPath(), one);
        for (File prior : folder.listFiles()) assert prior.setLastModified(now - 20000);
        byte[] full = new byte[8388608];
        for (int i = 30; i <= 35; i++) {
            full[0] = (byte)i;
            save(root, i, true, full);
            File f = new File(folder, i + "-hashes.bin");
            assert f.setLastModified(now - 10000 + i*100);
        }
        assert read(root, 30, true) == null;
        assert read(root, 31, true)[0] == 31;
        assert read(root, 35, true)[0] == 35;
        save(root, 32, true, full);
        assert Arrays.stream(folder.listFiles()).mapToLong(File::length).sum() <= 40L*1024*1024;
        assert Arrays.equals(Files.readAllBytes(unrelated.toPath()), one);
    }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    program = Path(tmp, 'CatalogueTest.java')
    program.write_text(test)
    subprocess.run(['javac', '--release', '17', '-d', tmp, str(source), str(program)], cwd=tmp, check=True)
    subprocess.run(['java', '-ea', '-cp', tmp, 'dev.thor.home.CatalogueTest'], cwd=tmp, check=True)
print('PASS console and hash isolation, 24-hour expiry, atomic replacement, 8 MiB entries and 40 MiB budget')
