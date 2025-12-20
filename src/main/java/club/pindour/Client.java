package club.pindour;

import club.pindour.event.EventBridge;
import club.pindour.ui.bridge.NativeBridge;

import meteordevelopment.orbit.EventBus;
import meteordevelopment.orbit.IEventBus;
import net.fabricmc.api.ClientModInitializer;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import java.lang.invoke.MethodHandles;

public class Client implements ClientModInitializer {
    
    public static final String   MOD_ID    = "pindour-client";
    public static final Logger   LOGGER    = LoggerFactory.getLogger(MOD_ID);
    public static final IEventBus EVENT_BUS = new EventBus();

    @Override
    public void onInitializeClient() {
        EVENT_BUS.registerLambdaFactory("club.pindour", (lookup, klass) ->
            (MethodHandles.Lookup) lookup.invoke(null, klass, MethodHandles.lookup()));

        try {
            NativeBridge.loadNativeLibrary();
            EventBridge.init();
        } catch (Exception e) {
            LOGGER.error("Failed to load native library", e);
        }
    }
}
