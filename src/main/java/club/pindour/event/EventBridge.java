package club.pindour.event;

import club.pindour.Client;

public class EventBridge {

    private static boolean init;

    public static void init() {
        if (init) return;
        init = true;
        Client.LOGGER.info("EventBridge initialized");
    }
}
