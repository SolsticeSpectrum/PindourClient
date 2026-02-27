package club.pindour;

import club.pindour.event.EventBridge;

import net.fabricmc.api.ClientModInitializer;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public class Client implements ClientModInitializer {

    public static final String MOD_ID = "pindour-client";
    public static final Logger LOGGER = LoggerFactory.getLogger(MOD_ID);

    @Override
    public void onInitializeClient() {
        try {
            NativeLoader.load();
            EventBridge.init();
        } catch (Exception e) {
            LOGGER.error("Failed to load native library", e);
        }
    }
}
