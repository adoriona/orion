#pragma once

#include "orion.h"

// Signed distance from a point of the box to its edge, negative inside.
float outer_distance(const OrionDrawItem& item, float x, float y);

// Coverage of the border at a point, given that of the whole box.
float border_coverage(const OrionDrawItem& item, float x, float y, float outer);

float coverage(float distance);
