#include "placement.hpp"

#include <algorithm>
#include <cmath>

#include "border.hpp"

namespace {

// Around a turned box, for its smooth edge.
constexpr float kEdge = 1.0f;

// The upright rect around a turned one, on screen.
void turned_bounds(const OrionDrawItem& item, float out[4]) {
  const float* m = item.matrix;
  float low[2] = {INFINITY, INFINITY};
  float high[2] = {-INFINITY, -INFINITY};
  for (int corner = 0; corner < 4; ++corner) {
    float x = corner % 2 ? item.rect[0] + item.rect[2] + kEdge : item.rect[0] - kEdge;
    float y = corner / 2 ? item.rect[1] + item.rect[3] + kEdge : item.rect[1] - kEdge;
    float at[2] = {m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]};
    for (int axis = 0; axis < 2; ++axis) {
      low[axis] = std::min(low[axis], at[axis]);
      high[axis] = std::max(high[axis], at[axis]);
    }
  }
  for (int axis = 0; axis < 2; ++axis) {
    out[axis] = low[axis];
    out[axis + 2] = high[axis] - low[axis];
  }
}

// How far inside a rect a point is, as coverage of its pixel.
float rect_cover(const float* rect, float x, float y) {
  float room_x = std::min(x - rect[0], rect[0] + rect[2] - x);
  float room_y = std::min(y - rect[1], rect[1] + rect[3] - y);
  return coverage(-room_x) * coverage(-room_y);
}

}  // namespace

Placement::Placement(const OrionDrawItem& item, int width, int height) : item_(item), right_(width), bottom_(height) {
  if (!item.turned) {
    limit(item.rect);
    limit(item.clip);
    return;
  }
  float bounds[4];
  turned_bounds(item, bounds);
  limit(bounds);
  limit(item.screen_clip);
}

void Placement::limit(const float* rect) {
  left_ = std::max(left_, int(std::floor(rect[0])));
  top_ = std::max(top_, int(std::floor(rect[1])));
  right_ = std::min(right_, int(std::ceil(rect[0] + rect[2])));
  bottom_ = std::min(bottom_, int(std::ceil(rect[1] + rect[3])));
}

Pixel Placement::locate(int x, int y) const {
  float at_x = x + 0.5f;
  float at_y = y + 0.5f;
  if (!item_.turned) return {x, y, at_x - item_.rect[0], at_y - item_.rect[1], 1.0f};
  const float* m = item_.matrix;
  float determinant = m[0] * m[3] - m[1] * m[2];
  float from_x = at_x - m[4];
  float from_y = at_y - m[5];
  float before_x = (m[3] * from_x - m[2] * from_y) / determinant;
  float before_y = (m[0] * from_y - m[1] * from_x) / determinant;
  return {x, y, before_x - item_.rect[0], before_y - item_.rect[1], rect_cover(item_.clip, before_x, before_y)};
}
