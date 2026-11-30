#define _GNU_SOURCE
#include <stdio.h>
#include <stdint.h>
#include <time.h>

typedef enum {
    STATE_RED,
    STATE_GREEN,
    STATE_YELLOW,
} TrafficLightState;

typedef struct {
    TrafficLightState state;
    int seconds_remaining;
} TrafficLight;

void traffic_light_init(TrafficLight *light) {
    light->state = STATE_RED;
    light->seconds_remaining = 5;
}

const char *state_to_string(TrafficLightState state) {
    switch (state) {
        case STATE_RED:
            return "RED";
        case STATE_GREEN:
            return "GREEN";
        case STATE_YELLOW:
            return "YELLOW";
        default:
            return "UNKNOWN";
    }
}

void traffic_light_tick(TrafficLight *light) {
    light->seconds_remaining--;

    if (light->seconds_remaining > 0) {
        return;
    }

    switch (light->state) {
        case STATE_RED:
            light->state = STATE_GREEN;
            light->seconds_remaining = 5;
            break;
        case STATE_GREEN:
            light->state = STATE_YELLOW;
            light->seconds_remaining = 1;
            break;
        case STATE_YELLOW:
            light->state = STATE_RED;
            light->seconds_remaining = 5;
            break;
    }

    printf("Transitioned to %s\n", state_to_string(light->state));
}

uint64_t monotonic_ms(void) {
    struct timespec ts;

    clock_gettime(CLOCK_MONOTONIC, &ts);

    return (uint64_t)ts.tv_sec * 1000ULL +
           (uint64_t)ts.tv_nsec / 1000000ULL;
}

int main(void) {
    TrafficLight light;
    uint64_t last_tick;

    traffic_light_init(&light);
    printf("Initial state: %s\n", state_to_string(light.state));
    last_tick = monotonic_ms();
    while (1) {
        uint64_t now = monotonic_ms();
        if (now - last_tick >= 1000) {
            last_tick += 1000;
            traffic_light_tick(&light);
        } else {
            // Sleep until the next tick instead of spinning at 100% CPU
            uint64_t wait_ms = last_tick + 1000 - now;
            struct timespec wait = {
                .tv_sec = (time_t)(wait_ms / 1000),
                .tv_nsec = (long)(wait_ms % 1000) * 1000000L,
            };
            nanosleep(&wait, NULL);
        }
    }

    return 0;
}
