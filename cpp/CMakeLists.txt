cmake_minimum_required(VERSION 3.26)
project(cmd_gen_core VERSION 0.1.0 LANGUAGES CXX C)

# Set C++ standard
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

# Include FetchContent module
include(FetchContent)

# Download llama.cpp
# Use GiteE mirror
set(LLAMA_CPP_URL "https://gitee.com/mirrors_ggerganov/llama.cpp/repository/archive/b5092.zip")

FetchContent_Declare(
    llama_cpp
    URL ${LLAMA_CPP_URL}
    URL_HASH SHA256=600995886ffa2df3890129ee2fcde156c02b72fadcfe1a0a4b16584803fd9fb8
    DOWNLOAD_EXTRACT_TIMESTAMP ON
)

# Configure llama.cpp
set(LLAMA_BUILD_TESTS OFF CACHE BOOL "" FORCE)
set(LLAMA_BUILD_EXAMPLES OFF CACHE BOOL "" FORCE)
set(LLAMA_BUILD_SERVER OFF CACHE BOOL "" FORCE)
set(LLAMA_BUILD_SHARED_LIBS OFF CACHE BOOL "" FORCE)
set(LLAMA_ALL_WARNINGS OFF CACHE BOOL "" FORCE)
set(LLAMA_FATAL_WARNINGS OFF CACHE BOOL "" FORCE)

# Detect and enable CUDA support
if(EXISTS "/usr/local/cuda" OR EXISTS "/opt/cuda" OR DEFINED ENV{CUDA_PATH})
    set(GGML_CUDA ON CACHE BOOL "" FORCE)
    message(STATUS "CUDA detected, enabling GPU acceleration")
else()
    message(STATUS "CUDA not found, using CPU only")
    set(GGML_CUDA OFF CACHE BOOL "" FORCE)
endif()

FetchContent_MakeAvailable(llama_cpp)

# Platform detection and compilation options
if(MSVC)
    # MSVC compiler options
    set(CMAKE_CXX_FLAGS "${CMAKE_CXX_FLAGS} /W4 /O2")
    set(CMAKE_CXX_FLAGS_DEBUG "${CMAKE_CXX_FLAGS_DEBUG} /Od /Zi")
    set(CMAKE_CXX_FLAGS_RELEASE "${CMAKE_CXX_FLAGS_RELEASE} /O2 /GL")
    set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>")

    # Disable some MSVC-specific warnings
    add_compile_options(/wd4244 /wd4267 /wd4146)

    message(STATUS "Using MSVC compiler")
elseif(CMAKE_CXX_COMPILER_ID STREQUAL "Clang" OR CMAKE_CXX_COMPILER_ID STREQUAL "AppleClang")
    # Clang compiler options
    set(CMAKE_CXX_FLAGS "${CMAKE_CXX_FLAGS} -Wall -Wextra -Wno-unused-parameter -O2")
    set(CMAKE_CXX_FLAGS_DEBUG "${CMAKE_CXX_FLAGS_DEBUG} -g -O0")
    set(CMAKE_CXX_FLAGS_RELEASE "${CMAKE_CXX_FLAGS_RELEASE} -O3 -DNDEBUG")

    message(STATUS "Using Clang compiler")
elseif(CMAKE_CXX_COMPILER_ID STREQUAL "GNU")
    # GCC compiler options
    set(CMAKE_CXX_FLAGS "${CMAKE_CXX_FLAGS} -Wall -Wextra -Wno-unused-parameter -O2")
    set(CMAKE_CXX_FLAGS_DEBUG "${CMAKE_CXX_FLAGS_DEBUG} -g -O0")
    set(CMAKE_CXX_FLAGS_RELEASE "${CMAKE_CXX_FLAGS_RELEASE} -O3 -DNDEBUG")

    message(STATUS "Using GCC compiler")
else()
    message(WARNING "Unknown compiler: ${CMAKE_CXX_COMPILER_ID}")
endif()

# Platform-specific definitions
if(WIN32)
    add_definitions(-DWIN32_LEAN_AND_MEAN -D_CRT_SECURE_NO_WARNINGS)
elseif(APPLE)
    add_definitions(-D_DARWIN_C_SOURCE)
elseif(UNIX AND NOT APPLE)
    add_definitions(-D_POSIX_C_SOURCE=200809L)
endif()

# Static library
add_library(cmd_gen_core STATIC src/model.cpp)

# Set include directories (for compilation)
target_include_directories(cmd_gen_core PRIVATE
    "${CMAKE_CURRENT_SOURCE_DIR}/include"
    "${llama_cpp_SOURCE_DIR}/include"
    "${llama_cpp_SOURCE_DIR}/src"
    "${llama_cpp_SOURCE_DIR}/ggml/include"
    "${llama_cpp_SOURCE_DIR}/ggml/src"
)

# Link llama.cpp
target_link_libraries(cmd_gen_core PRIVATE ggml_static llama_static)

# Link system libraries
if(UNIX)
    target_link_libraries(cmd_gen_core PRIVATE pthread m dl)
endif()

if(WIN32)
    target_link_libraries(cmd_gen_core PRIVATE ws2_32)
endif()

# Export CMake config for other projects
include(GNUInstallDirs)
install(TARGETS cmd_gen_core
    ARCHIVE DESTINATION ${CMAKE_INSTALL_LIBDIR}
    LIBRARY DESTINATION ${CMAKE_INSTALL_LIBDIR}
    RUNTIME DESTINATION ${CMAKE_INSTALL_BINDIR}
)
install(DIRECTORY include/ DESTINATION ${CMAKE_INSTALL_INCLUDEDIR})