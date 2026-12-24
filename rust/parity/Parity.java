package dev.thor.home;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import org.json.*;

/** Answers the same cases as the Rust parity example, using the unmodified R370 classes. */
final class Parity {
    private static List<String> strings(JSONArray values) {
        List<String> out = new ArrayList<>();
        for (int i = 0; i < values.length(); i++) out.add(values.getString(i));
        return out;
    }

    private static Object orNull(Object value) { return value == null ? JSONObject.NULL : value; }

    private static JSONArray answer(JSONObject c) throws Exception {
        JSONArray out = new JSONArray();
        switch (c.getString("op")) {
            case "title":
                return out.put(ScrapeNames.clean(c.getString("name"))).put(ScrapeNames.key(c.getString("name")));
            case "system":
                return out.put(orNull(Emulators.system(c.getString("path"))));
            case "players": {
                Set<String> installed = new LinkedHashSet<>(strings(c.getJSONArray("installed")));
                String system = c.getString("system");
                return out.put(new JSONArray(Emulators.players(system, installed, false)))
                        .put(new JSONArray(Emulators.players(system, installed, true)))
                        .put(orNull(Emulators.core(system, c.getString("core"))));
            }
            case "cover": {
                Covers covers = new Covers();
                for (String name : strings(c.getJSONArray("files"))) covers.add(name, "uri:" + name);
                return out.put(orNull(covers.find(c.getString("game"))));
            }
            case "id": {
                String name = c.getString("name");
                return out.put(UUID.nameUUIDFromBytes(name.getBytes(StandardCharsets.UTF_8)).toString())
                        .put(RomFingerprint.supported(c.getString("system"), name));
            }
            case "user": {
                UserSystems rules;
                try { rules = UserSystems.parse(c.getString("file")); }
                catch (IOException invalid) { return out.put("invalid"); }
                JSONArray found = new JSONArray();
                for (String path : strings(c.getJSONArray("paths")))
                    found.put(orNull(rules.match(c.getString("root"), path)));
                return out.put(rules.summary()).put(found);
            }
            case "merge": {
                JSONObject files = c.getJSONObject("files");
                OfflineCatalog catalog = new OfflineCatalog();
                CompanionIndex companion = new CompanionIndex();
                JSONArray taken = new JSONArray();
                for (String path : strings(c.getJSONArray("offers")))
                    taken.put((OfflineCatalog.accepts(path) && catalog.offer(path, path)) || companion.offer(path, path));
                JSONArray games = companion.merge(c.getJSONArray("games"), uri -> open(files, uri), () -> false);
                catalog.merge(games, uri -> open(files, uri), () -> false, 3000000);
                return out.put(taken).put(games);
            }
            default: throw new AssertionError(c);
        }
    }

    private static InputStream open(JSONObject files, String uri) throws IOException {
        if (!files.has(uri)) throw new FileNotFoundException(uri);
        return new ByteArrayInputStream(files.getString(uri).getBytes(StandardCharsets.UTF_8));
    }

    public static void main(String[] args) throws Exception {
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        PrintStream out = new PrintStream(new FileOutputStream(FileDescriptor.out), false, "UTF-8");
        for (String line; (line = in.readLine()) != null;) out.println(answer(new JSONObject(line)));
        out.flush();
    }
}
