"""Constants for the RustDo integration."""

DOMAIN = "rustdo"
CONF_HUB = "hub"
CONF_KEY = "key"
# How often to catch up with the hub (RustDo's own devices check every 30 seconds).
SCAN_SECONDS = 30

# RustDo sharing (RustDo 0.6.1 and later), the default instead of your own hub.
SERVICE = "https://hub.rustdo.app"
