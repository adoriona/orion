cmake_minimum_required(VERSION 3.16)
project(orion_host_cpp CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

set(ORION_ROOT "${CMAKE_CURRENT_SOURCE_DIR}/../.." CACHE PATH "Orion repository root")
set(ORION_LIB "${ORION_ROOT}/target/debug/liborion_capi.a" CACHE FILEPATH "orion-capi static library")

add_executable(orion-host-cpp src/main.cpp src/shop_host.cpp src/canvas.cpp src/border.cpp src/placement.cpp)
target_include_directories(orion-host-cpp PRIVATE "${ORION_ROOT}/packages/orion-capi/include")
target_link_libraries(orion-host-cpp PRIVATE "${ORION_LIB}" pthread dl m)
