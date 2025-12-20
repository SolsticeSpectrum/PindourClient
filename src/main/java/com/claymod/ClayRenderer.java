package com.claymod;

import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.List;

public class ClayRenderer {
    private static boolean libLoaded;
    private long instanceId = -1;

    private static native long nativeInit(int width, int height);
    private static native List<ClayRenderCmd> nativeRenderAndGetCommands(
        long instanceId,
        int width,
        int height,
        float mouseX,
        float mouseY,
        boolean mouseDown,
        float scrollX,
        float scrollY,
        float deltaTime
    );
    private static native byte[] nativeGetFontData();
    private static native int nativeGetImageCount();
    private static native byte[] nativeGetImageData(int imageId);
    private static native void nativeDestroy(long instanceId);

    public static void loadNativeLibrary() {
        if (libLoaded) return;

        try {
            String os = System.getProperty("os.name").toLowerCase();
            String lib, path;

            if (os.contains("linux")) {
                lib = "libclay_native.so";
                path = "/natives/linux/" + lib;
            } else if (os.contains("windows")) {
                lib = "clay_native.dll";
                path = "/natives/windows/" + lib;
            } else if (os.contains("mac")) {
                lib = "libclay_native.dylib";
                path = "/natives/macos/" + lib;
            } else {
                throw new UnsupportedOperationException("Unsupported OS: " + os);
            }

            InputStream is = ClayRenderer.class.getResourceAsStream(path);
            if (is == null) throw new IOException("Native library not found: " + path);

            Path temp = Files.createTempFile("clay_native", lib.substring(lib.lastIndexOf('.')));
            Files.copy(is, temp, StandardCopyOption.REPLACE_EXISTING);
            is.close();

            System.load(temp.toAbsolutePath().toString());
            temp.toFile().deleteOnExit();
            libLoaded = true;
        } catch (Exception e) {
            throw new RuntimeException("Failed to load native library", e);
        }
    }

    public void init(int w, int h) {
        if (!libLoaded) loadNativeLibrary();
        instanceId = nativeInit(w, h);
    }

    public List<ClayRenderCmd> updateAndGetCommands(
        int width,
        int height,
        float mouseX,
        float mouseY,
        boolean mouseDown,
        float scrollX,
        float scrollY,
        float deltaTime
    ) {
        if (instanceId == -1) return List.of();
        return nativeRenderAndGetCommands(
            instanceId,
            width,
            height,
            mouseX,
            mouseY,
            mouseDown,
            scrollX,
            scrollY,
            deltaTime
        );
    }

    public void destroy() {
        if (instanceId != -1) {
            nativeDestroy(instanceId);
            instanceId = -1;
        }
    }

    public long getInstanceId() {
        return instanceId;
    }

    public static byte[] getFontData() {
        if (!libLoaded) loadNativeLibrary();
        return nativeGetFontData();
    }

    public static int getImageCount() {
        if (!libLoaded) loadNativeLibrary();
        return nativeGetImageCount();
    }

    public static byte[] getImageData(int imageId) {
        if (!libLoaded) loadNativeLibrary();
        return nativeGetImageData(imageId);
    }
}
