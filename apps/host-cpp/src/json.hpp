#ifndef ORION_HOST_CPP_JSON_HPP
#define ORION_HOST_CPP_JSON_HPP

#include <cstdlib>
#include <optional>
#include <string>

// Just enough JSON for the example: build flat objects and arrays, read one integer field.
namespace json {

inline std::string quote(const std::string& text) {
  std::string out = "\"";
  for (char c : text) {
    if (c == '"' || c == '\\') out += '\\';
    out += c;
  }
  return out + "\"";
}

class Object {
 public:
  Object& add(const std::string& key, const std::string& value) {
    body_ += (body_.empty() ? "" : ",") + quote(key) + ":" + value;
    return *this;
  }
  std::string str() const { return "{" + body_ + "}"; }

 private:
  std::string body_;
};

class Array {
 public:
  Array& add(const std::string& value) {
    body_ += (body_.empty() ? "" : ",") + value;
    return *this;
  }
  std::string str() const { return "[" + body_ + "]"; }

 private:
  std::string body_;
};

inline std::optional<long long> int_field(const char* json, const std::string& key) {
  std::string text(json);
  std::size_t at = text.find(quote(key));
  if (at == std::string::npos) return std::nullopt;
  at = text.find(':', at);
  if (at == std::string::npos) return std::nullopt;
  const char* start = text.c_str() + at + 1;
  char* end = nullptr;
  long long value = std::strtoll(start, &end, 10);
  if (end == start) return std::nullopt;
  return value;
}

}  // namespace json

#endif
