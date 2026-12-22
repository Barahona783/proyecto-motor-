cmake_minimum_required(VERSION 3.20)
project(proyecto_motor_cpp_sdk LANGUAGES CXX)

add_library(proyecto_motor_hello_plugin MODULE examples/hello_plugin.cpp)
target_include_directories(proyecto_motor_hello_plugin PRIVATE include)
target_compile_features(proyecto_motor_hello_plugin PRIVATE cxx_std_17)
set_target_properties(
  proyecto_motor_hello_plugin
  PROPERTIES CXX_EXTENSIONS OFF
)
