// C++17 wrapper over orion.h: owns the runtime, turns error statuses into exceptions.
#ifndef ORION_HPP
#define ORION_HPP

#include <array>
#include <cstddef>
#include <cstdint>
#include <functional>
#include <memory>
#include <optional>
#include <stdexcept>
#include <string>
#include <string_view>

#include "orion.h"

namespace orion {

class Error : public std::runtime_error {
 public:
  using std::runtime_error::runtime_error;
};

// The UI hit its memory or time limit and was stopped: drop the runtime, show the default screen.
class LimitExceeded : public Error {
 public:
  using Error::Error;
};

// Orion failed inside this runtime: drop it and create a new one.
class Crashed : public Error {
 public:
  using Error::Error;
};

template <typename T>
class Span {
 public:
  Span(const T* data, std::size_t size) : data_(data), size_(size) {}
  const T* begin() const { return data_; }
  const T* end() const { return data_ + size_; }
  std::size_t size() const { return size_; }
  bool empty() const { return size_ == 0; }
  const T& operator[](std::size_t i) const { return data_[i]; }

 private:
  const T* data_;
  std::size_t size_;
};

using LogFn = std::function<void(OrionLogLevel, std::string_view)>;

struct Config {
  std::string bundle_dir;
  std::string host_schema_json;
  float width = 1280;
  float height = 720;
  float scale = 1;
  LogFn log;
  bool community = false;
  std::size_t memory_limit = 0;
  std::uint32_t time_limit_ms = 0;
};

struct DisplayList {
  Span<OrionDrawItem> items;
  std::uint32_t width;
  std::uint32_t height;
};

using Rect = std::array<float, 4>;

enum class Action : std::uint32_t {
  Up = ORION_ACTION_UP,
  Down = ORION_ACTION_DOWN,
  Left = ORION_ACTION_LEFT,
  Right = ORION_ACTION_RIGHT,
  Next = ORION_ACTION_NEXT,
  Previous = ORION_ACTION_PREVIOUS,
  Activate = ORION_ACTION_ACTIVATE,
  Cancel = ORION_ACTION_CANCEL,
};

enum class Key : std::uint32_t {
  Backspace = ORION_KEY_BACKSPACE,
  Delete = ORION_KEY_DELETE,
  Left = ORION_KEY_LEFT,
  Right = ORION_KEY_RIGHT,
  Home = ORION_KEY_HOME,
  End = ORION_KEY_END,
  Enter = ORION_KEY_ENTER,
};

class Runtime {
 public:
  explicit Runtime(const Config& config) : log_(std::make_unique<LogFn>(config.log)) {
    OrionConfig c{};
    c.abi_version = ORION_ABI_VERSION;
    c.bundle_dir = config.bundle_dir.c_str();
    c.host_schema_json = config.host_schema_json.empty() ? nullptr : config.host_schema_json.c_str();
    c.width = config.width;
    c.height = config.height;
    c.scale = config.scale;
    c.community = config.community;
    c.memory_limit = config.memory_limit;
    c.time_limit_ms = config.time_limit_ms;
    if (*log_) {
      c.log = &Runtime::forward_log;
      c.log_user = log_.get();
    }
    char error[kErrorLen] = {};
    runtime_.reset(orion_runtime_new(&c, error, kErrorLen));
    if (!runtime_) throw Error(error);
  }

  bool update(double now_ms) {
    bool changed = false;
    check(orion_update(get(), now_ms, &changed));
    return changed;
  }

  void set_viewport(float width, float height, float scale) {
    check(orion_set_viewport(get(), width, height, scale));
  }

  // Where the pointer is before it first moves: only the styles follow.
  void pointer_rest(float x, float y) { check(orion_pointer_rest(get(), x, y)); }

  // These return whether the pointer is over something of the UI.
  bool pointer_move(float x, float y) {
    bool over = false;
    check(orion_pointer_move(get(), x, y, &over));
    return over;
  }
  bool pointer_down(float x, float y) {
    bool over = false;
    check(orion_pointer_down(get(), x, y, &over));
    return over;
  }
  bool pointer_up(float x, float y) {
    bool over = false;
    check(orion_pointer_up(get(), x, y, &over));
    return over;
  }

  // Returns whether the UI took the step; see orion_action.
  bool action(Action action) {
    bool taken = false;
    check(orion_action(get(), static_cast<std::uint32_t>(action), &taken));
    return taken;
  }

  bool touch_start(std::uint64_t id, float x, float y) {
    bool over = false;
    check(orion_touch_start(get(), id, x, y, &over));
    return over;
  }
  void touch_move(std::uint64_t id, float x, float y) { check(orion_touch_move(get(), id, x, y)); }
  void touch_end(std::uint64_t id, float x, float y) { check(orion_touch_end(get(), id, x, y)); }
  void touch_cancel(std::uint64_t id) { check(orion_touch_cancel(get(), id)); }
  bool animating() const { return orion_animating(get()); }
  void text_input(std::string_view utf8) { check(orion_text_input(get(), std::string(utf8).c_str())); }
  void key(Key key) { check(orion_key(get(), static_cast<std::uint32_t>(key))); }

  std::optional<Rect> text_input_rect() {
    Rect rect{};
    if (!orion_text_input_rect(get(), rect.data())) return std::nullopt;
    return rect;
  }
  void set_reduced_motion(bool reduced) { check(orion_set_reduced_motion(get(), reduced)); }
  void set_text_scale(float scale) { check(orion_set_text_scale(get(), scale)); }
  // JSON array of accessibility nodes; see orion_accessibility_json.
  std::string accessibility_json() {
    const char* json = orion_accessibility_json(get());
    return json ? std::string(json) : std::string();
  }

  bool click(float x, float y) {
    pointer_move(x, y);
    pointer_down(x, y);
    return pointer_up(x, y);
  }

  bool scroll(float x, float y, float dx, float dy) { return orion_scroll(get(), x, y, dx, dy); }

  void set_state(std::string_view key, std::string_view value_json) {
    check(orion_set_state(get(), std::string(key).c_str(), std::string(value_json).c_str()));
  }

  void emit(std::string_view name, std::string_view payload_json) {
    check(orion_emit(get(), std::string(name).c_str(), std::string(payload_json).c_str()));
  }

  Span<OrionCommand> take_commands() {
    std::size_t count = 0;
    const OrionCommand* commands = orion_take_commands(get(), &count);
    return {commands, count};
  }

  void reply(std::uint64_t id, std::string_view result_json) {
    check(orion_reply(get(), id, std::string(result_json).c_str(), nullptr));
  }

  void reply_error(std::uint64_t id, std::string_view message) {
    check(orion_reply(get(), id, nullptr, std::string(message).c_str()));
  }

  DisplayList display_list() {
    std::size_t count = 0;
    std::uint32_t width = 0;
    std::uint32_t height = 0;
    const OrionDrawItem* items = orion_display_list(get(), &count, &width, &height);
    return {{items, count}, width, height};
  }

  Span<OrionGlyphUpload> take_glyph_uploads() {
    std::size_t count = 0;
    const OrionGlyphUpload* uploads = orion_take_glyph_uploads(get(), &count);
    return {uploads, count};
  }

  Span<OrionImageUpload> take_image_uploads() {
    std::size_t count = 0;
    const OrionImageUpload* uploads = orion_take_image_uploads(get(), &count);
    return {uploads, count};
  }

  // rgba: width * height * 4 straight-alpha bytes, or null for a texture the host draws itself.
  std::uint32_t set_image(std::string_view src, std::uint32_t width, std::uint32_t height,
                          const std::uint8_t* rgba) {
    std::uint32_t id = 0;
    check(orion_set_image(get(), std::string(src).c_str(), width, height, rgba, &id));
    return id;
  }

  // A font for text laid out from now on; `bytes` is a TrueType or OpenType file.
  void add_font(const std::uint8_t* bytes, std::size_t length, std::string_view family,
                std::uint16_t weight = 400) {
    check(orion_add_font(get(), bytes, length, std::string(family).c_str(), weight));
  }

  std::optional<std::string> text_by_class(std::string_view class_name) {
    const char* text = orion_text_by_class(get(), std::string(class_name).c_str());
    if (!text) return std::nullopt;
    return std::string(text);
  }

  std::optional<Rect> box_by_class(std::string_view class_name) {
    Rect rect{};
    if (!orion_box_by_class(get(), std::string(class_name).c_str(), rect.data())) return std::nullopt;
    return rect;
  }

  std::uint32_t requested_permissions() const { return orion_requested_permissions(get()); }
  std::uint32_t granted_permissions() const { return orion_granted_permissions(get()); }
  void grant_permissions(std::uint32_t granted) { check(orion_grant_permissions(get(), granted)); }

  OrionRuntime* get() const { return runtime_.get(); }

 private:
  static constexpr std::size_t kErrorLen = 1024;

  struct Free {
    void operator()(OrionRuntime* runtime) const { orion_runtime_free(runtime); }
  };

  static void forward_log(void* user, OrionLogLevel level, const char* message) {
    (*static_cast<LogFn*>(user))(level, message);
  }

  void check(OrionStatus status) {
    if (status == ORION_STATUS_LIMIT_EXCEEDED) throw LimitExceeded(orion_last_error(get()));
    if (status == ORION_STATUS_CRASHED) throw Crashed(orion_last_error(get()));
    if (status != ORION_STATUS_OK) throw Error(orion_last_error(get()));
  }

  std::unique_ptr<LogFn> log_;
  std::unique_ptr<OrionRuntime, Free> runtime_;
};

}  // namespace orion

#endif  // ORION_HPP
