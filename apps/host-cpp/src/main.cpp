#include <fstream>
#include <iostream>
#include <sstream>
#include <string>

#include "canvas.hpp"
#include "messages.hpp"
#include "orion.hpp"
#include "shop_host.hpp"

namespace {

constexpr float kWidth = 640;
constexpr float kHeight = 400;
constexpr double kFrameMs = 16.0;
constexpr int kSettleFrames = 4;
constexpr int kRestockId = 3;
constexpr int kRestockCount = 2;

struct Expect {
  const char* class_name;
  const char* text;
};

constexpr Expect kOpened[] = {{"coins", "40"}};
constexpr Expect kDenied[] = {
    {"coins", "40"},
    {"message", "host command shop.buy failed: shop.buy needs the command:gameplay permission"}};
constexpr Expect kBought[] = {{"coins", "28"}, {"message", "Bought Lantern, 28 coins left"}};
constexpr Expect kRestocked[] = {{"message", "Map restocked (+2)"}};

class Session {
 public:
  Session(orion::Runtime& runtime, ShopHost& host, Canvas& canvas)
      : runtime_(runtime), host_(host), canvas_(canvas) {}

  void settle() {
    for (int i = 0; i < kSettleFrames; ++i) {
      runtime_.update(now_);
      host_.handle_commands();
      for (const OrionGlyphUpload& upload : runtime_.take_glyph_uploads()) canvas_.upload(upload);
      for (const OrionImageUpload& upload : runtime_.take_image_uploads()) canvas_.upload(upload);
      now_ += kFrameMs;
    }
  }

  template <std::size_t N>
  bool expect(const Expect (&expects)[N]) {
    for (const Expect& e : expects) {
      auto text = runtime_.text_by_class(e.class_name);
      if (text.value_or("") != e.text) {
        std::cerr << messages::expected(e.class_name, e.text, text.value_or("")) << '\n';
        return false;
      }
      std::cout << messages::passed(e.class_name, *text) << '\n';
    }
    return true;
  }

  bool click(const char* class_name) {
    auto box = runtime_.box_by_class(class_name);
    if (!box) {
      std::cerr << messages::missing(class_name) << '\n';
      return false;
    }
    const orion::Rect& r = *box;
    if (runtime_.click(r[0] + r[2] / 2, r[1] + r[3] / 2)) return true;
    std::cerr << messages::not_over(class_name) << '\n';
    return false;
  }

 private:
  orion::Runtime& runtime_;
  ShopHost& host_;
  Canvas& canvas_;
  double now_ = 0;
};

struct PermissionName {
  std::uint32_t bit;
  const char* name;
};

constexpr PermissionName kPermissionNames[] = {
    {ORION_PERMISSION_STATE_READ, "state:read"},
    {ORION_PERMISSION_COMMAND_UI, "command:ui"},
    {ORION_PERMISSION_COMMAND_GAMEPLAY, "command:gameplay"},
};

std::string permission_names(std::uint32_t bits) {
  std::string names;
  for (const PermissionName& p : kPermissionNames) {
    if (bits & p.bit) names += (names.empty() ? "" : " ") + std::string(p.name);
  }
  return names;
}

void report_permissions(const orion::Runtime& runtime) {
  std::cout << messages::permissions(messages::kRequested, permission_names(runtime.requested_permissions()))
            << '\n'
            << messages::permissions(messages::kGranted, permission_names(runtime.granted_permissions()))
            << '\n';
}

bool shot(orion::Runtime& runtime, Canvas& canvas, const std::string& dir, const char* name) {
  if (dir.empty()) return true;
  std::string path = dir + "/" + name;
  canvas.clear();
  canvas.draw(runtime.display_list());
  if (!canvas.write_ppm(path)) return false;
  std::cout << messages::wrote(path) << '\n';
  return true;
}

bool read_file(const std::string& path, std::string& out) {
  std::ifstream in(path);
  if (!in) return false;
  std::stringstream buffer;
  buffer << in.rdbuf();
  out = buffer.str();
  return true;
}

}  // namespace

int main(int argc, char** argv) {
  if (argc != 3 && !(argc == 5 && std::string(argv[3]) == messages::kOutFlag)) {
    std::cerr << messages::kUsage << '\n';
    return 2;
  }
  orion::Config config;
  config.bundle_dir = argv[1];
  config.width = kWidth;
  config.height = kHeight;
  config.log = [](OrionLogLevel, std::string_view message) { std::cerr << message << '\n'; };
  config.community = true;
  std::string shots = argc == 5 ? argv[4] : "";
  if (!read_file(argv[2], config.host_schema_json)) {
    std::cerr << messages::unreadable(argv[2]) << '\n';
    return 1;
  }
  try {
    orion::Runtime runtime(config);
    ShopHost host(runtime);
    Canvas canvas{std::uint32_t(kWidth), std::uint32_t(kHeight)};
    Session session(runtime, host, canvas);
    host.register_textures();
    host.publish();
    session.settle();
    report_permissions(runtime);
    if (!session.expect(kOpened) || !session.click("buy")) return 1;
    session.settle();
    if (!session.expect(kDenied) || !shot(runtime, canvas, shots, "denied.ppm")) return 1;
    std::cout << messages::kPlayerAccepts << '\n';
    runtime.grant_permissions(runtime.requested_permissions());
    report_permissions(runtime);
    if (!session.click("buy")) return 1;
    session.settle();
    if (!session.expect(kBought)) return 1;
    host.restock(kRestockId, kRestockCount);
    session.settle();
    if (!session.expect(kRestocked) || !shot(runtime, canvas, shots, "final.ppm")) return 1;
    if (runtime.action(orion::Action::Cancel)) return 1;
    std::cout << messages::kCancelFree << '\n';
  } catch (const orion::LimitExceeded& error) {
    std::cerr << messages::kStopped << error.what() << '\n';
    return 1;
  } catch (const orion::Error& error) {
    std::cerr << error.what() << '\n';
    return 1;
  }
  return 0;
}
