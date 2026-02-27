package club.pindour;

import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;

public class NativeLoader {

    private static boolean loaded;

    public static void load() {
        if (loaded) return;

        try {
            String os = System.getProperty("os.name").toLowerCase();
            String lib;
            String path;

            if (os.contains("linux")) {
                lib = "libpindour.so";
                path = "/natives/linux/" + lib;
            } else if (os.contains("windows")) {
                lib = "pindour.dll";
                path = "/natives/windows/" + lib;
            } else if (os.contains("mac")) {
                lib = "libpindour.dylib";
                path = "/natives/macos/" + lib;
            } else
                throw new UnsupportedOperationException("Unsupported OS: " + os);

            InputStream is = NativeLoader.class.getResourceAsStream(path);
            if (is == null) throw new IOException("Native library not found: " + path);

            Path temp = Files.createTempFile("pindour", lib.substring(lib.lastIndexOf('.')));
            Files.copy(is, temp, StandardCopyOption.REPLACE_EXISTING);
            is.close();

            System.load(temp.toAbsolutePath().toString());
            temp.toFile().deleteOnExit();
            loaded = true;
        } catch (Exception e) {
            throw new RuntimeException("Failed to load native library", e);
        }
    }

    public static boolean isLoaded() {
        return loaded;
    }
}
