#include "canvas.hpp"

#include <algorithm>
#include <cmath>
#include <fstream>

namespace {

constexpr int kChannels = 3;
constexpr int kRgba = 4;
constexpr float kMaxByte = 255.0f;

Canvas::Key key_of(const OrionGlyphKey& key) { return {key.font, key.glyph, key.size}; }

float rounded_box(float px, float py, float hx, float hy, float r) {
  float qx = std::abs(px) - hx + r;
  float qy = std::abs(py) - hy + r;
  float outside = std::hypot(std::max(qx, 0.0f), std::max(qy, 0.0f));
  return outside + std::min(std::max(qx, qy), 0.0f) - r;
}

float coverage(float distance) { return std::clamp(0.5f - distance, 0.0f, 1.0f); }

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

bool Canvas::bounds(const float* rect, const float* clip, int out[4]) const {
  out[0] = std::max({0, int(std::floor(rect[0])), int(std::floor(clip[0]))});
  out[1] = std::max({0, int(std::floor(rect[1])), int(std::floor(clip[1]))});
  out[2] = std::min({int(width_), int(std::ceil(rect[0] + rect[2])), int(std::ceil(clip[0] + clip[2]))});
  out[3] = std::min({int(height_), int(std::ceil(rect[1] + rect[3])), int(std::ceil(clip[1] + clip[3]))});
  return out[0] < out[2] && out[1] < out[3];
}

void Canvas::rect(const OrionDrawItem& item) {
  int box[4];
  if (!bounds(item.rect, item.clip, box)) return;
  float hx = item.rect[2] * 0.5f;
  float hy = item.rect[3] * 0.5f;
  float r = std::min(item.radius, std::min(hx, hy));
  for (int y = box[1]; y < box[3]; ++y) {
    for (int x = box[0]; x < box[2]; ++x) {
      float d = rounded_box(x + 0.5f - item.rect[0] - hx, y + 0.5f - item.rect[1] - hy, hx, hy, r);
      float outer = coverage(d);
      float inner = item.border_width > 0 ? coverage(d + item.border_width) : outer;
      float edge = item.border_color[3] * (outer - inner);
      float fill = item.color[3] * outer * (1 - edge);
      float rgb[kChannels];
      for (int c = 0; c < kChannels; ++c) rgb[c] = item.color[c] * fill + item.border_color[c] * edge;
      blend(x, y, rgb, fill + edge);
    }
  }
}

void Canvas::glyph(const OrionDrawItem& item) {
  auto found = masks_.find(key_of(item.glyph));
  if (found == masks_.end()) return;
  const Mask& mask = found->second;
  int box[4];
  if (!bounds(item.rect, item.clip, box)) return;
  int left = int(item.rect[0]);
  int top = int(item.rect[1]);
  for (int y = box[1]; y < box[3]; ++y) {
    for (int x = box[0]; x < box[2]; ++x) {
      int mx = x - left;
      int my = y - top;
      if (mx < 0 || my < 0 || mx >= int(mask.width) || my >= int(mask.height)) continue;
      float a = mask.alpha[std::size_t(my) * mask.width + mx] / kMaxByte * item.color[3];
      float rgb[kChannels] = {item.color[0] * a, item.color[1] * a, item.color[2] * a};
      blend(x, y, rgb, a);
    }
  }
}

// Nearest texel of the piece of the premultiplied picture, tinted, faded by opacity and masked by the rounded corners.
void Canvas::image(const OrionDrawItem& item) {
  auto found = pictures_.find(item.image);
  if (found == pictures_.end() || item.rect[2] <= 0 || item.rect[3] <= 0) return;
  const Picture& picture = found->second;
  int box[4];
  if (!bounds(item.rect, item.clip, box)) return;
  float hx = item.rect[2] * 0.5f;
  float hy = item.rect[3] * 0.5f;
  float r = std::min(item.radius, std::min(hx, hy));
  for (int y = box[1]; y < box[3]; ++y) {
    for (int x = box[0]; x < box[2]; ++x) {
      float px = x + 0.5f - item.rect[0];
      float py = y + 0.5f - item.rect[1];
      float sx = item.source[0] + px / item.rect[2] * item.source[2];
      float sy = item.source[1] + py / item.rect[3] * item.source[3];
      auto tx = std::min(picture.width - 1, std::uint32_t(std::max(sx, 0.0f)));
      auto ty = std::min(picture.height - 1, std::uint32_t(std::max(sy, 0.0f)));
      const std::uint8_t* texel = &picture.rgba[(std::size_t(ty) * picture.width + tx) * kRgba];
      float fade = item.color[3] * coverage(rounded_box(px - hx, py - hy, hx, hy, r));
      float rgb[kChannels];
      for (int c = 0; c < kChannels; ++c) rgb[c] = texel[c] / kMaxByte * item.color[c] * fade;
      blend(x, y, rgb, texel[3] / kMaxByte * fade);
    }
  }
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
