"""Host-side source and classifier checks with Python 3 and JDK 17+. No SDK needed."""
import subprocess
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path

base = Path(__file__).resolve().parents[1] / 'app/src/main'
java = base / 'java/dev/thor/home'
ET.parse(base / 'AndroidManifest.xml')
parser = """
import com.sun.source.util.JavacTask;
import javax.tools.*;
import java.util.*;
class Parse {
  public static void main(String[] names) throws Exception {
    JavaCompiler compiler = ToolProvider.getSystemJavaCompiler();
    try (StandardJavaFileManager files = compiler.getStandardFileManager(null, null, null)) {
      DiagnosticCollector<JavaFileObject> problems = new DiagnosticCollector<>();
      JavacTask t = (JavacTask)compiler.getTask(null,files,problems,List.of("--release","17","-proc:none"), null,files.getJavaFileObjects(names));
      for (var unit: t.parse()) System.out.println(unit.getSourceFile().getName());
      problems.getDiagnostics().forEach(System.err::println);
      if (!problems.getDiagnostics().isEmpty()) throw new AssertionError("Java parse diagnostics");
    }
  }
}
"""
source = (java / 'Emulators.java').read_text()
# Compile the exact platform rules independently of the Android package resolver.
rules = source[source.index('    private static final Map'):source.index('    Emulators(Activity')]
tests = """
    public static void main(String[] args) {
        String[][] examples = {
            {"ROMs/n3ds/My Game.CCI", "3DS"}, {"ds/game.nds","NDS"},
            {"gc/test.rvz","GameCube"}, {"psx/subfolder/demo.chd","PS1"},
            {"Dreamcast/a.gdi","Dreamcast"}, {"mame/game.zip","Arcade"},
            {"PS2/DISC.ISO","PS2"}, {"snes/test.sfc","SNES"},
            {"gba/test.GBA","GBA"}, {"ROMs/Zelda.z64","N64"},
            {"Switch/Demo.NUP","Peanuts Native"}, {"games/Test.nutshell","Peanuts Native"},
            {"Peanuts/backup.zip",null}, {"PS2/Peanuts Native/disc.iso",null},
            {"Peanuts Native/short.NuTsHeLl","Peanuts Native"}, {"peanuts/test.NSP","Switch"},
            {"Switch/example.nsp","Switch"}, {"roms/test.7z",null},
            {"temp/readme.txt",null}, {"roms/.hidden.gba",null},
            {"roms/unknown.iso",null}, {"roms/PSP/nested/demo.cso","PSP"}
        };
        for (String[] e: examples) {
            if (!Objects.equals(system(e[0]),e[1])) throw new AssertionError(Arrays.toString(e));
        }
        var installed = Set.of("com.retroarch", "org.azahar_emu.azahar", "com.example.other");
        Set<String> pn = Set.of("dev.nxnative.android.peanuts","dev.nxnative.android","dev.eden.eden_emulator","com.retroarch");
        if (!choosePackages("Peanuts Native",pn,true).equals(List.of("dev.nxnative.android.peanuts","dev.nxnative.android"))) throw new AssertionError();
        if (!choosePackages("Switch",pn,false).equals(List.of("dev.eden.eden_emulator"))) throw new AssertionError();
        if (!choosePackages("Peanuts Native",Set.of("com.retroarch"),false).isEmpty()) throw new AssertionError();
        if (!choosePackages("3DS",installed,true).equals(List.of("org.azahar_emu.azahar","com.retroarch"))) throw new AssertionError();
        if (!choosePackages("3DS",installed,false).equals(List.of("org.azahar_emu.azahar"))) throw new AssertionError();
        if (!choosePackages("GB",installed,false).equals(List.of("com.retroarch"))) throw new AssertionError();
        if (!choosePackages("GB",Set.of("com.retroarch.ra32","com.retroarch.aarch64"),true)
                 .equals(List.of("com.retroarch.aarch64","com.retroarch.ra32"))) throw new AssertionError();
        for (var input: List.of("sameboy"," sameboy_libretro ","sameboy_libretro_android.so","sameboy_libretro.so"))
            if (!"sameboy_libretro_android.so".equals(coreFilename("GB",input))) throw new AssertionError(input);
        if (!"gambatte_libretro_android.so".equals(coreFilename("GB",null))) throw new AssertionError();
        if (coreFilename("3DS","") != null || coreFilename("GB","../other") != null ||
            coreFilename("GB","_libretro_android.so") != null) throw new AssertionError();
        System.out.println("Passed 4 package selection and 8 core filename checks");
        System.out.println("Passed " + examples.length + " classifier examples");
    }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    parser_file = Path(tmp) / 'Parse.java'
    parser_file.write_text(parser)
    subprocess.run(['java', parser_file, *sorted(java.glob('*.java'))], check=True)
    test_file = Path(tmp) / 'Classifier.java'
    test_file.write_text('import java.util.*; class Classifier {\n' + rules + tests)
    subprocess.run(['java', '--source', '17', test_file], check=True)

for xml in (base / 'res').rglob('*.xml'):
    ET.parse(xml)
with tempfile.TemporaryDirectory() as tmp:
    check = Path(tmp) / 'Matching.java'
    check.write_text((java / 'Covers.java').read_text() + """
class Matching {
    static int permutations(int mask, int[] order, int at) {
        String[] files={"Demo.png","DEMO.PNG","demo.webp","demo.jpg","Demo.JPEG","demo.svg"};
        String[] uris={"z","y","c","b","a","0"};
        if (at == files.length) {
            Covers c = new Covers();
            for (int i: order) c.add(files[i], uris[i]);
            if (!"y".equals(c.find("demo.cue"))) throw new AssertionError(java.util.Arrays.toString(order));
            return 1;
        }
        int count = 0;
        for (int i=0; i<files.length; i++) {
            if ((mask & (1<<i))!=0) continue;
            order[at]=i;
            count += permutations(mask | (1<<i), order, at+1);
        }
        return count;
    }
    public static void main(String[] args) {
        Covers c = new Covers();
        c.add("Example.JPG","a");
        c.add("example.webp","b");
        if (!"b".equals(c.find("EXAMPLE.chd"))) throw new AssertionError();
        c.add("example.png","c");
        if (!"c".equals(c.find("Example.cue"))) throw new AssertionError();
        if (c.find("other.iso")!=null || Covers.valid("example.svg")) throw new AssertionError();
        c.add("Long.Name.jpeg","d");
        if (!"d".equals(c.find("long.name.nsp"))) throw new AssertionError();
        if (permutations(0,new int[6],0)!=720) throw new AssertionError();
        System.out.println("Cover matching passed in all 720 scan orders");
    }
}
""")
    subprocess.run(['javac','--release','17','-d',tmp,check],check=True)
    subprocess.run(['java','-cp',tmp,'dev.thor.home.Matching'],check=True)
