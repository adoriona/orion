#include "shop_host.hpp"

#include <array>
#include <cmath>
#include <cstdint>

#include "json.hpp"
#include "messages.hpp"

namespace {

constexpr int kStartCoins = 40;
constexpr const char* kCoins = "shop.coins";
constexpr const char* kItems = "shop.items";
constexpr const char* kRestocked = "shop.restocked";
constexpr const char* kBuy = "shop.buy";
constexpr const char* kId = "id";
constexpr const char* kCoinTexture = "host:coin";
constexpr std::uint32_t kCoinSize = 16;
constexpr float kCoinRim = 6.0f;
constexpr float kCoinShine[2] = {3.0f, 5.0f};
constexpr std::array<std::uint8_t, 4> kRim = {168, 116, 26, 255};
constexpr std::array<std::uint8_t, 4> kGold = {242, 193, 78, 255};
constexpr std::array<std::uint8_t, 4> kShine = {255, 241, 176, 255};
constexpr std::array<std::uint8_t, 4> kClear = {0, 0, 0, 0};

// The game's own texture for `<img src="host:coin">`: a gold disc with a rim and a shine.
std::vector<std::uint8_t> coin_pixels() {
  std::vector<std::uint8_t> pixels;
  float half = kCoinSize * 0.5f;
  for (std::uint32_t y = 0; y < kCoinSize; ++y) {
    for (std::uint32_t x = 0; x < kCoinSize; ++x) {
      float dx = x + 0.5f - half;
      float dy = y + 0.5f - half;
      float d = std::hypot(dx, dy);
      bool shine = dx < 0 && dy < 0 && d > kCoinShine[0] && d < kCoinShine[1];
      const auto& color = d > half ? kClear : d > kCoinRim ? kRim : shine ? kShine : kGold;
      pixels.insert(pixels.end(), color.begin(), color.end());
    }
  }
  return pixels;
}

}  // namespace

ShopHost::ShopHost(orion::Runtime& runtime)
    : runtime_(runtime),
      coins_(kStartCoins),
      items_({{1, "Lantern", 12, 3}, {2, "Rope", 5, 10}, {3, "Map", 30, 1}}) {}

void ShopHost::publish() {
  runtime_.set_state(kCoins, std::to_string(coins_));
  runtime_.set_state(kItems, items_json());
}

void ShopHost::register_textures() {
  std::vector<std::uint8_t> coin = coin_pixels();
  runtime_.set_image(kCoinTexture, kCoinSize, kCoinSize, coin.data());
}

void ShopHost::handle_commands() {
  for (const OrionCommand& command : runtime_.take_commands()) {
    if (std::string(command.name) == kBuy) {
      buy(command.id, command.args_json);
    } else {
      runtime_.reply_error(command.id, messages::unknown_command(command.name));
    }
  }
}

void ShopHost::restock(int id, int count) {
  Item* item = find(id);
  if (!item) return;
  item->stock += count;
  runtime_.set_state(kItems, items_json());
  json::Object payload;
  payload.add("name", json::quote(item->name)).add("count", std::to_string(count));
  runtime_.emit(kRestocked, payload.str());
}

void ShopHost::buy(std::uint64_t command, const char* args_json) {
  auto id = json::int_field(args_json, kId);
  Item* item = id ? find(int(*id)) : nullptr;
  if (!item) return runtime_.reply_error(command, messages::no_item(args_json));
  if (item->stock == 0) return runtime_.reply_error(command, messages::sold_out(item->name));
  if (coins_ < item->price) {
    return runtime_.reply_error(command, messages::too_expensive(item->name, item->price));
  }
  coins_ -= item->price;
  item->stock -= 1;
  publish();
  runtime_.reply(command, std::to_string(coins_));
}

ShopHost::Item* ShopHost::find(int id) {
  for (Item& item : items_) {
    if (item.id == id) return &item;
  }
  return nullptr;
}

std::string ShopHost::items_json() const {
  json::Array array;
  for (const Item& item : items_) {
    json::Object object;
    object.add("id", std::to_string(item.id))
        .add("name", json::quote(item.name))
        .add("price", std::to_string(item.price))
        .add("stock", std::to_string(item.stock));
    array.add(object.str());
  }
  return array.str();
}
