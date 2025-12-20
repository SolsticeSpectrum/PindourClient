package club.pindour.ui.bridge;

import club.pindour.ui.RenderCmd;

import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.List;

public class NativeBridge {
    
    private static boolean loaded;
    private long           inst = -1;

    private static native long nativeInit(int width, int height);
    private static native List<RenderCmd> nativeRenderAndGetCommands(
        long inst, int width, int height,
        float mouseX, float mouseY, boolean mouseDown,
        float scrollY, float deltaTime
    );

    private static native byte[] nativeGetFontData();
    private static native int nativeGetImageCount();
    private static native byte[] nativeGetImageData(int imgId);
    private static native void nativeDestroy(long inst);

    public static void loadNativeLibrary() {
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
            } else {
                throw new UnsupportedOperationException("Unsupported OS: " + os);
            }

            InputStream is = NativeBridge.class.getResourceAsStream(path);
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

    public void init(int w, int h) {
        if (!loaded) loadNativeLibrary();
        inst = nativeInit(w, h);
    }

    public List<RenderCmd> updateAndGetCommands(
        int width, int height,
        float mouseX, float mouseY,
        boolean mouseDown, float scrollY,
        float deltaTime
    ) {
        if (inst == -1) return List.of();
        return nativeRenderAndGetCommands(
            inst, width, height,
            mouseX, mouseY, mouseDown,
            scrollY, deltaTime
        );
    }

    public void destroy() {
        if (inst != -1) {
            nativeDestroy(inst);
            inst = -1;
        }
    }

    public static byte[] getFontData() {
        if (!loaded) loadNativeLibrary();
        return nativeGetFontData();
    }

    public static int getImageCount() {
        if (!loaded) loadNativeLibrary();
        return nativeGetImageCount();
    }

    public static byte[] getImageData(int imgId) {
        if (!loaded) loadNativeLibrary();
        return nativeGetImageData(imgId);
    }
}
