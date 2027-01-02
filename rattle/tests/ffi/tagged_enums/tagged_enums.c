// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// An enum with fields is a tag and then a union, as C writes one by hand. One comes back in registers, the other in memory.

#include <stdint.h>

typedef struct {
  enum { CIRCLE, RECTANGLE, NOTHING } tag;
  union {
    float radius;
    struct { float width, height; } rectangle;
  };
} Shape;

typedef struct {
  uint8_t tag;
  union {
    struct { uint64_t x, y; } moved;
    struct { uint64_t start[0]; uint8_t code; uint16_t count; } key;
  };
} Event;

float area(Shape it) {
  return it.tag == CIRCLE ? 3 * it.radius * it.radius : it.tag == RECTANGLE ? it.rectangle.width * it.rectangle.height : 0;
}

Shape turned(Shape it) {
  if (it.tag != RECTANGLE) return it;
  return (Shape){RECTANGLE, .rectangle = {it.rectangle.height, it.rectangle.width}};
}

void clear(Shape *to, unsigned long count) {
  for (unsigned long index = 0; index < count; index++)
    if (to[index].tag == CIRCLE) to[index] = (Shape){RECTANGLE, .rectangle = {to[index].radius, 2}};
    else to[index].tag = NOTHING;
}

Event next(Event it) {
  if (it.tag == 0) return (Event){1, .key = {.code = it.moved.x, .count = it.moved.y}};
  return (Event){0, .moved = {it.key.count, it.key.code}};
}

Shape applied(Shape (*to)(Shape), Shape it) { return to(it); }
