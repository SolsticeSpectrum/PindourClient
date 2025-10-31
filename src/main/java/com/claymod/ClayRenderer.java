package com.claymod;

import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.List;

public class ClayRenderer {
    private static boolean libLoaded;
    private long instanceId = -1;
    private final List<RenderCmd> cmds = new ArrayList<>();

    private static native long nativeInit(int width, int height);
    private static native int nativeRenderAndGetCommands(long instanceId);
    private static native void nativeGetCommandData(long instanceId, int commandIndex, float[] dataArray);
    private static native void nativeDestroy(long instanceId);

    public static class RenderCmd {
        public float x, y, w, h;
        public float r, g, b, a;
        public float rtl, rtr, rbl, rbr;
        public int type;

        public RenderCmd(float[] d) {
            x = d[0]; y = d[1]; w = d[2]; h = d[3];
            r = d[4]; g = d[5]; b = d[6]; a = d[7];
            rtl = d[8]; rtr = d[9]; rbl = d[10]; rbr = d[11];
            type = (int)d[12];
        }
    }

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

    public List<RenderCmd> updateAndGetCommands() {
        if (instanceId == -1) return cmds;

        cmds.clear();
        int count = nativeRenderAndGetCommands(instanceId);
        float[] data = new float[13];
        for (int i = 0; i < count; i++) {
            nativeGetCommandData(instanceId, i, data);
            cmds.add(new RenderCmd(data));
        }
        return cmds;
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
}
