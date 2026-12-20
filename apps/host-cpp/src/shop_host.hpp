#ifndef ORION_HOST_CPP_SHOP_HOST_HPP
#define ORION_HOST_CPP_SHOP_HOST_HPP

#include <string>
#include <vector>

#include "orion.hpp"

// The game side of the shop: owns coins and stock, publishes them as host state and answers the
// UI's `shop.buy` commands. A real game would use its own JSON library instead of json.hpp.
class ShopHost {
 public:
  explicit ShopHost(orion::Runtime& runtime);
  void publish();
  void register_textures();
  void handle_commands();
  void restock(int id, int count);

 private:
  struct Item {
    int id;
    std::string name;
    int price;
    int stock;
  };

  void buy(std::uint64_t command, const char* args_json);
  Item* find(int id);
  std::string items_json() const;

  orion::Runtime& runtime_;
  int coins_;
  std::vector<Item> items_;
};

#endif
