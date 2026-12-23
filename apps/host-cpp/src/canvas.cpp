#include "canvas.hpp"

#include <algorithm>
#include <cmath>
#include <fstream>

#include "border.hpp"
#include "placement.hpp"

namespace {

constexpr int kChannels = 3;
constexpr int kRgba = 4;
constexpr float kMaxByte = 255.0f;

Canvas::Key key_of(const OrionGlyphKey& key) { return {key.font, key.glyph, key.size}; }

// The nearest one of the piece: a pixel at its edge never takes the neighbour's.
std::uint32_t texel_inside(float at, float from, float length, std::uint32_t size) {
  float last = std::max(from, std::ceil(from + length) - 1);
  return std::min(size - 1, std::uint32_t(std::clamp(at, std::max(from, 0.0f), std::max(last, 0.0f))));
}

}  // namespace

Canvas::Canvas(std::uint32_t width, std::uint32_t height)
    : width_(width), height_(height), rgb_(std::size_t(width) * height * kChannels, 0.0f) {}

void Canvas::clear() { std::fill(rgb_.begin(), rgb_.end(), 0.0f); }

void Canvas::upload(const OrionGlyphUpload& upload) {
  std::size_t size = std::size_t(upload.width) * upload.height;
  masks_[key_of(upload.key)] = {upload.width, upload.height, {upload.alpha, upload.alpha + size}};
}

void Canvas::upload(const OrionImageUpload& upload) {
  std::size_t size = std::size_t(upload.width) * upload.height * kRgba;
  pictures_[upload.id] = {upload.width, upload.height, {upload.rgba, upload.rgba + size}};
}

void Canvas::draw(const orion::DisplayList& list) {
  for (const OrionDrawItem& item : list.items) {
    switch (item.kind) {
      case ORION_DRAW_KIND_RECT:
        rect(item);
        break;
      case ORION_DRAW_KIND_GLYPH:
        glyph(item);
        break;
      case ORION_DRAW_KIND_IMAGE:
        image(item);
        break;
    }
  }
}

void Canvas::rect(const OrionDrawItem& item) {
  Placement(item, int(width_), int(height_)).each([&](const Pixel& at) {
    float outer = coverage(outer_distance(item, at.across, at.down));
    float edge = item.border_color[3] * border_coverage(item, at.across, at.down, outer);
    float fill = item.color[3] * outer * (1 - edge);
    float rgb[kChannels];
    for (int c = 0; c < kChannels; ++c) rgb[c] = (item.color[c] * fill + item.border_color[c] * edge) * at.cover;
    blend(at.x, at.y, rgb, (fill + edge) * at.cover);
  });
}

// Nearest texel of the mask, which is as large as the item unless a transform stretches it.
void Canvas::glyph(const OrionDrawItem& item) {
  auto found = masks_.find(key_of(item.glyph));
  if (found == masks_.end()) return;
  const Mask& mask = found->second;
  Placement(item, int(width_), int(height_)).each([&](const Pixel& at) {
    int mx = int(std::floor(at.across / item.rect[2] * mask.width));
    int my = int(std::floor(at.down / item.rect[3] * mask.height));
    if (mx < 0 || my < 0 || mx >= int(mask.width) || my >= int(mask.height)) return;
    float a = mask.alpha[std::size_t(my) * mask.width + mx] / kMaxByte * item.color[3] * at.cover;
    float rgb[kChannels] = {item.color[0] * a, item.color[1] * a, item.color[2] * a};
    blend(at.x, at.y, rgb, a);
  });
}

// Nearest texel of the piece of the premultiplied picture, tinted, faded by opacity and masked by the rounded corners.
void Canvas::image(const OrionDrawItem& item) {
  auto found = pictures_.find(item.image);
  if (found == pictures_.end() || item.rect[2] <= 0 || item.rect[3] <= 0) return;
  const Picture& picture = found->second;
  Placement(item, int(width_), int(height_)).each([&](const Pixel& at) {
    float sx = item.source[0] + at.across / item.rect[2] * item.source[2];
    float sy = item.source[1] + at.down / item.rect[3] * item.source[3];
    std::uint32_t tx = texel_inside(sx, item.source[0], item.source[2], picture.width);
    std::uint32_t ty = texel_inside(sy, item.source[1], item.source[3], picture.height);
    const std::uint8_t* texel = &picture.rgba[(std::size_t(ty) * picture.width + tx) * kRgba];
    float distance = outer_distance(item, at.across, at.down);
    float edge = item.turned && item.joined ? float(distance <= 0) : coverage(distance);
    float fade = item.color[3] * edge * at.cover;
    float rgb[kChannels];
    for (int c = 0; c < kChannels; ++c) rgb[c] = texel[c] / kMaxByte * item.color[c] * fade;
    blend(at.x, at.y, rgb, texel[3] / kMaxByte * fade);
  });
}

void Canvas::blend(int x, int y, const float* rgb, float alpha) {
  float* dst = &rgb_[(std::size_t(y) * width_ + x) * kChannels];
  for (int c = 0; c < kChannels; ++c) dst[c] = rgb[c] + dst[c] * (1.0f - alpha);
}

bool Canvas::write_ppm(const std::string& path) const {
  std::ofstream out(path, std::ios::binary);
  out << "P6\n" << width_ << ' ' << height_ << "\n255\n";
  for (float value : rgb_) {
    out.put(char(std::lround(std::clamp(value, 0.0f, 1.0f) * kMaxByte)));
  }
  return bool(out);
}
