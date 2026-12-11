# MQTT: how a reading leaves the gateway

Modbus (`modbus.md`) carries a reading from the charge controller to the gateway. MQTT carries
it from the gateway to whoever wants it: a dashboard, a logger, another device.

Source: MQTT Version 3.1.1, OASIS Standard (2014),
<https://docs.oasis-open.org/mqtt/mqtt/v3.1.1/mqtt-v3.1.1.html>

## Three parts: publisher, broker, subscriber

```
T2: m6-publish  --publish-->  Mosquitto (localhost:1883)  --deliver-->  T1: mosquitto_sub
    (gateway, source)         (broker, routes by topic)                 (dashboard, receiver)
```

1. T1 starts first and tells the broker "send me anything under `edge/#`".
2. T2 publishes one message to the topic `edge/gw1/battery_v`.
3. The broker sees the topic matches `edge/#` and forwards the message to T1, which prints it.

- The publisher and the subscriber never talk to each other; both talk only to the broker.
- The publisher does not know who, or how many, are listening. On site, T2 is the gateway and
  T1 could be several dashboards on other machines.

## Nobody subscribed: the message is gone, unless retained

Run on the Mac (Mosquitto 2.1.4, 2026-12-11), with no subscriber running during the publish:

```
--- 1: publish with nobody subscribed, then subscribe
Timed out
(exit 27: nothing arrived)
--- 2: publish RETAINED, then subscribe
edge/gw1/demo kept
```

- A normal message goes only to the subscribers present at that moment.
- A RETAINED message (`mosquitto_pub -r`) is also kept by the broker, one per topic, and sent
  at once to each new subscriber. A dashboard opened later sees the last reading straight away.

## Topics and wildcards (spec 4.7)

| # | Filter | Matches | Does not match |
|---|---|---|---|
| 1 | `edge/gw1/battery_v` | that topic only | `edge/gw2/battery_v` |
| 2 | `edge/+/battery_v` | one level: `edge/gw1/battery_v`, `edge/gw2/battery_v` | `edge/gw1/x/battery_v` |
| 3 | `edge/#` | everything below `edge/` | `site/gw1/battery_v` |

- Wildcards are for SUBSCRIBING only; a publisher always names one full topic.

## Commands

```
mosquitto -v
```

```
mosquitto_sub -v -t 'edge/#'
```

```
mosquitto_pub -t edge/gw1/battery_v -m '{"last":12.5}'
```

- `mosquitto` on the Mac is `/opt/homebrew/sbin/mosquitto`, which may not be on `PATH`. With no
  config file it starts in local-only mode: only this machine can connect.
- `-v` on `mosquitto_sub` prints the topic before each message.
