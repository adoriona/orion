#include "border.hpp"

#include <algorithm>
#include <cmath>
#include <limits>

namespace {

constexpr int kSides = 4;
constexpr int kAllSides = 0b1111;
enum Side { kTop, kRight, kBottom, kLeft };

float box_radius(const OrionDrawItem& item) {
  return std::min(item.radius, std::min(item.rect[2], item.rect[3]) * 0.5f);
}

// Distance to an ellipse centred on the origin; exact when both radii are equal.
float ellipse_distance(float x, float y, float rx, float ry) {
  float scaled = std::hypot(x / rx, y / ry);
  float slope = std::hypot(x / (rx * rx), y / (ry * ry));
  return scaled * (scaled - 1.0f) / slope;
}

// Distance to the edge between border and padding; each corner is as round as its widths leave it.
float inner_distance(const OrionDrawItem& item, float x, float y) {
  const float* widths = item.border_widths;
  float width_x = widths[x < item.rect[2] * 0.5f ? kLeft : kRight];
  float width_y = widths[y < item.rect[3] * 0.5f ? kTop : kBottom];
  float edge_x = width_x - std::min(x, item.rect[2] - x);
  float edge_y = width_y - std::min(y, item.rect[3] - y);
  float radius = box_radius(item);
  float rx = radius - width_x;
  float ry = radius - width_y;
  if (rx > 0 && ry > 0 && edge_x + rx > 0 && edge_y + ry > 0) return ellipse_distance(edge_x + rx, edge_y + ry, rx, ry);
  return std::max(edge_x, edge_y);
}

// Two sides meet on the line from the outer corner to the inner one.
int side_at(const OrionDrawItem& item, float x, float y) {
  const float depths[kSides] = {y, item.rect[2] - x, item.rect[3] - y, x};
  int nearest = kTop;
  float least = std::numeric_limits<float>::max();
  for (int side = 0; side < kSides; ++side) {
    float width = item.border_widths[side];
    if (width <= 0 || depths[side] / width >= least) continue;
    least = depths[side] / width;
    nearest = side;
  }
  return nearest;
}

}  // namespace

float coverage(float distance) { return std::clamp(0.5f - distance, 0.0f, 1.0f); }

float outer_distance(const OrionDrawItem& item, float x, float y) {
  float half_x = item.rect[2] * 0.5f;
  float half_y = item.rect[3] * 0.5f;
  float radius = box_radius(item);
  float qx = std::abs(x - half_x) - half_x + radius;
  float qy = std::abs(y - half_y) - half_y + radius;
  float outside = std::hypot(std::max(qx, 0.0f), std::max(qy, 0.0f));
  return outside + std::min(std::max(qx, qy), 0.0f) - radius;
}

float border_coverage(const OrionDrawItem& item, float x, float y, float outer) {
  const float* widths = item.border_widths;
  if (std::none_of(widths, widths + kSides, [](float width) { return width > 0; })) return 0;
  if (item.border_sides != kAllSides && !(item.border_sides >> side_at(item, x, y) & 1)) return 0;
  return std::max(outer - coverage(inner_distance(item, x, y)), 0.0f);
}
