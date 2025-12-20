package com.claymod;

import meteordevelopment.orbit.EventBus;
import meteordevelopment.orbit.IEventBus;
import net.fabricmc.api.ClientModInitializer;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import java.lang.invoke.MethodHandles;

public class ClayMod implements ClientModInitializer {
    public static final String MOD_ID = "clay-mod";
    public static final Logger LOGGER = LoggerFactory.getLogger(MOD_ID);
    public static final IEventBus EVENT_BUS = new EventBus();

    @Override
    public void onInitializeClient() {
        EVENT_BUS.registerLambdaFactory("com.claymod", (lookupInMethod, klass) ->
            (MethodHandles.Lookup) lookupInMethod.invoke(null, klass, MethodHandles.lookup()));

        try {
            ClayRenderer.loadNativeLibrary();
            EventBridge.init();
        } catch (Exception e) {
            LOGGER.error("Failed to load native library", e);
        }
    }
}
