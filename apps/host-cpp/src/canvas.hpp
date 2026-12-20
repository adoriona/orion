#ifndef ORION_HOST_CPP_CANVAS_HPP
#define ORION_HOST_CPP_CANVAS_HPP

#include <cstdint>
#include <map>
#include <string>
#include <tuple>
#include <vector>

#include "orion.hpp"

// Software rasterizer for the display list: premultiplied blending, rounded rects with borders,
// 8-bit glyph masks, pictures and clip rects, the same math as the GPU renderer.
class Canvas {
 public:
  using Key = std::tuple<std::uint16_t, std::uint16_t, std::uint16_t>;

  Canvas(std::uint32_t width, std::uint32_t height);
  void clear();
  void upload(const OrionGlyphUpload& upload);
  void upload(const OrionImageUpload& upload);
  void draw(const orion::DisplayList& list);
  bool write_ppm(const std::string& path) const;

 private:
  struct Mask {
    std::uint32_t width;
    std::uint32_t height;
    std::vector<std::uint8_t> alpha;
  };

  struct Picture {
    std::uint32_t width;
    std::uint32_t height;
    std::vector<std::uint8_t> rgba;
  };

  void rect(const OrionDrawItem& item);
  void glyph(const OrionDrawItem& item);
  void image(const OrionDrawItem& item);
  void blend(int x, int y, const float* rgb, float alpha);
  bool bounds(const float* rect, const float* clip, int out[4]) const;

  std::uint32_t width_;
  std::uint32_t height_;
  std::vector<float> rgb_;
  std::map<Key, Mask> masks_;
  std::map<std::uint32_t, Picture> pictures_;
};

#endif
