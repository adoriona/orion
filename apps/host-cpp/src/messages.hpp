#ifndef ORION_HOST_CPP_MESSAGES_HPP
#define ORION_HOST_CPP_MESSAGES_HPP

#include <string>

namespace messages {

inline const char* const kUsage = "usage: orion-host-cpp <bundle dir> <host schema> [--out shots dir]";
inline const char* const kOutFlag = "--out";

inline std::string unknown_command(const std::string& name) { return "unknown command " + name; }
inline std::string no_item(const std::string& args) { return "no item for " + args; }
inline std::string sold_out(const std::string& name) { return name + " is sold out"; }
inline std::string too_expensive(const std::string& name, int price) {
  return name + " costs " + std::to_string(price);
}
inline std::string unreadable(const std::string& path) { return "cannot read " + path; }
inline std::string not_over(const std::string& class_name) {
  return "the UI leaves the pointer to the game at ." + class_name;
}
inline std::string missing(const std::string& class_name) { return "no element ." + class_name; }
inline std::string expected(const std::string& class_name, const std::string& want, const std::string& got) {
  return "." + class_name + ": expected \"" + want + "\", got \"" + got + "\"";
}
inline std::string passed(const std::string& class_name, const std::string& text) {
  return "ok ." + class_name + " = " + text;
}
inline std::string wrote(const std::string& path) { return "wrote " + path; }
inline std::string permissions(const std::string& what, const std::string& names) {
  return what + ": " + (names.empty() ? "none" : names);
}
inline const char* const kRequested = "requested";
inline const char* const kGranted = "granted";
inline const char* const kPlayerAccepts = "player accepts the requested permissions";
inline const char* const kCancelFree = "nothing in the UI took the cancel: a game would close the shop now";
inline const char* const kStopped = "the UI was stopped, falling back to the default screen: ";

}  // namespace messages

#endif
