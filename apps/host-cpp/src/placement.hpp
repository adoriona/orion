#pragma once

#include "orion.h"

// A pixel an item can touch.
struct Pixel {
  int x;
  int y;
  // Its centre, from the corner of the item and before the item turns.
  float across;
  float down;
  // How much of it the clip leaves.
  float cover;
};

// Finds the pixels of the screen an item covers, turned or not.
class Placement {
 public:
  Placement(const OrionDrawItem& item, int width, int height);

  template <class Paint>
  void each(Paint paint) const {
    for (int y = top_; y < bottom_; ++y) {
      for (int x = left_; x < right_; ++x) {
        Pixel pixel = locate(x, y);
        if (pixel.cover > 0) paint(pixel);
      }
    }
  }

 private:
  Pixel locate(int x, int y) const;
  void limit(const float* rect);

  const OrionDrawItem& item_;
  int left_ = 0;
  int top_ = 0;
  int right_;
  int bottom_;
};
