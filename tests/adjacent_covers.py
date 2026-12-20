"""Test the shipped directory index offline. Timings exclude Android I/O and image decoding."""
from pathlib import Path
from tempfile import TemporaryDirectory
from subprocess import run

folder = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home'
check = r'''
class AdjacentCovers {
    private static void verify(Covers directory, String rom, String expected) {
        String actual = directory.find(rom);
        if (!java.util.Objects.equals(expected,actual))
            throw new AssertionError(rom + " expected " + expected + " got " + actual);
    }
    private static void cases() {
        Covers a = new Covers();
        a.add("Orbit.png", "neutral");
        a.add("Orbit (Europe).jpg", "europe");
        a.add("Orbit (Japan).webp", "japan");
        a.add("Orbit II.png", "sequel");
        a.add("Orbit (Disc 1).png", "disc-one");
        a.add("Orbit 3 (Japan).png", "other");
        a.add("Orbit 3 (USA).jpg", "another");
        verify(a, "Orbit (USA).sfc", "neutral");
        verify(a, "ORBIT (EUROPE).cue", "europe");
        verify(a, "Orbit (Japan) (Rev 1).sfc", "japan");
        verify(a, "Orbit (Rev. A) [USA, Europe].chd", "neutral");
        verify(a, "Orbit  (USA,Japan) [Revision 12].nsp", "neutral");
        verify(a, "Orbit (Disc 1) (Europe).cue", "disc-one");
        verify(a, "Orbit II (World).zip", "sequel");
        verify(a, "Orbit 3 (USA) (Rev B).nds", "another");
        for (String suffix : new String[]{" 2 (USA)", " 3", " 3 (World)", " 4", " (Disc 2)",
                " (USA) (Disc 2)", " (Disc 1) (Hack)", " (Hack) (USA)", " (Prototype)",
                " (Edition)", " [Beta]", " (Deluxe)", " (USA Rev 2)", " [U]", " (USA]",
                " (USA) (Europe) (Japan)", " (World Wide)", " (Japan, Beta)", " (Revival)",
                " (Rev 1) (Rev 2)", " (v2.0)", " (Translated) (Rev 1)", " (Bonus)"}) {
            verify(a, "Orbit" + suffix + ".rom", null);
        }
        verify(a, null, null);
        verify(a, "Orbit " + "(USA) ".repeat(2000) + "(World).iso", null);
        a.add("Orbit (USA).jpeg", "specific");
        verify(a, "Orbit (USA).iso", "specific");
        a.add("Orbit (USA).png", "better");
        verify(a, "Orbit (USA) (Rev A).iso", "better");
        verify(a, "Orbit (USA) (En,Fr,De) (Rev 1).nds", "better");
        verify(a, "Orbit [En, Fr, De] (Europe) (Rev 1).nds", "neutral");
        verify(a, "Orbit (USA) (En-US,Fr-CA,Es-419,Pt-BR,Zh-Hans,Zh-Hant).nds", "better");
        verify(a, "Orbit (En,Fr,Es,De,It,Pt,Ja,Ko,Zh,Nl,Sv,No,Fi,Da,Ru,Pl,Cs,El,Tr,Ar).nds", "neutral");
        verify(a, "Orbit (Disc 1) (USA) (En,Fr).cue", "disc-one");
        a.add("Orbit (Europe) (En,Fr,De).jpeg", "specific-languages");
        verify(a, "Orbit (Europe) (En,Fr,De).nds", "specific-languages");
        verify(a, "Orbit (Europe) (En,Fr,De) (Rev A).nds", "specific-languages");
        for (String suffix : new String[]{" (It)", " (It,Deluxe)", " (En,Fr-Pro)", " (En,Japan)", " (En,Fr,Hack)", " (En,Fr] (USA)",
                " (USA) (Disk 2) (En,Fr)", " (En,Fr) (Ja,Zh)", " (EN,)", " (En,,Es)", " (En,Xx)"}) {
            verify(a, "Orbit" + suffix + ".nds", null);
        }
        Covers b = new Covers();
        verify(b, "Orbit (USA).iso", null);
        b.add("Orbit (Europe).png", "only-europe");
        verify(b, "Orbit (USA).iso", null);
        verify(b, "Orbit.iso", null);
        verify(b, "Orbit (USA) (En,Fr,De).iso", null);
    }
    private static void library(int size, boolean report) {
        String[] names = new String[size], roms = new String[size], expected = new String[size];
        for (int i=0; i<size; i++) {
            String title = "Pilot " + i;
            names[i] = title + ".png";
            roms[i] = title + switch (i % 4) {
                case 0 -> ".sfc";
                case 1 -> " (USA).sfc";
                case 2 -> " (Japan) (Rev 1).sfc";
                default -> " (Hack) (USA).sfc";
            };
            expected[i] = i%4 == 3 ? null : names[i];
        }
        long before = System.nanoTime();
        Covers index = new Covers();
        for (String name : names) index.add(name,name);
        long built = System.nanoTime();
        for (int i=0; i<size; i++) verify(index,roms[i],expected[i]);
        long done = System.nanoTime();
        if (report) System.out.printf(Locale.ROOT,
            "PASS %,d local lookups, %,d exact, %,d region or revision, %,d intentionally unresolved. "
            + "Host JVM index %.2f ms, lookup + verification %.2f ms.%n",
            size, size/4, size/2, size/4, (built-before)/1e6, (done-built)/1e6);
    }
    public static void main(String[] args) {
        cases();
        library(2000, false);
        library(20000, true);
    }
}
'''
with TemporaryDirectory() as tmp:
    main = Path(tmp) / 'AdjacentCovers.java'
    main.write_text((folder / 'Covers.java').read_text() + check)
    run(['javac','--release','17','-d',tmp,main],check=True)
    run(['java','-cp',tmp,'dev.thor.home.AdjacentCovers'],check=True)
