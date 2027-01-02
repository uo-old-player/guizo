# rattle-mqtt

Pure-Rattle Sans-I/O **OASIS MQTT v3.1.1 and MQTT v5.0** binary packet encoder/decoder, streaming TCP `MqttFramer`, hierarchical `+` / `#` wildcard `TopicRouter` trie (enforcing `$SYS` isolation rules), and QoS 0/1/2 packet-ID state tracker.

## Features

- **MQTT v3.1.1 & v5.0 Wire Codec**: Full packet suite (`CONNECT`, `CONNACK`, `PUBLISH`, `PUBACK`, `PUBREC`, `PUBREL`, `PUBCOMP`, `SUBSCRIBE`, `SUBACK`, `UNSUBSCRIBE`, `UNSUBACK`, `PINGREQ`, `PINGRESP`, `DISCONNECT`) including MQTT 5.0 Properties (`ContentType`, `UserProperty`, `MessageExpiryInterval`).
- **Wildcard Topic Trie (`TopicRouter`)**: Fast single-level `+` and multi-level `#` subscription matching with strict OASIS §4.7 validation and `$`-prefixed system topic isolation.
- **Streaming `MqttFramer`**: Incremental variable-byte length TCP stream framing with bounded `max_packet_bytes`.

## License

Apache-2.0
