package com.claymod;

import net.fabricmc.api.ClientModInitializer;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public class ClayMod implements ClientModInitializer {
    public static final String MOD_ID = "clay-mod";
    public static final Logger LOGGER = LoggerFactory.getLogger(MOD_ID);

    @Override
    public void onInitializeClient() {
        try {
            ClayRenderer.loadNativeLibrary();
        } catch (Exception e) {
            LOGGER.error("Failed to load native library", e);
        }
    }
}
