# ENVIRONMENT SMOKE TEST, not product code.
#
# Builds the same C++ two ways:
#   - `diogenes-smoke-kde-cpp`: an ordinary KDE executable (CMake + ECM).
#   - `diogenes_smoke_kde`: a static library exposing one `extern "C"`
#     function, which ../build.rs links into a Rust binary.
#
# The executable doubles as the link-line oracle for the Rust build: build.rs
# asks CMake's file API what this target links against, instead of guessing
# where each KF6 module lives.
cmake_minimum_required(VERSION 3.24)
project(diogenes-smoke-kde VERSION 0.0.0 LANGUAGES CXX)

set(QT_MIN_VERSION "6.8.0")
set(KF_MIN_VERSION "6.10.0")

find_package(ECM ${KF_MIN_VERSION} REQUIRED NO_MODULE)
set(CMAKE_MODULE_PATH ${ECM_MODULE_PATH})

include(KDEInstallDirs)
include(KDECMakeSettings)
include(KDECompilerSettings NO_POLICY_SCOPE)

find_package(Qt6 ${QT_MIN_VERSION} REQUIRED COMPONENTS Widgets)
find_package(KF6 ${KF_MIN_VERSION} REQUIRED COMPONENTS
	CoreAddons
	I18n
	Config
	ConfigWidgets
	XmlGui
	WidgetsAddons
	KIO
	Archive
	JobWidgets
	Notifications
	Crash
	DBusAddons
	ColorScheme
	IconThemes
)

add_library(diogenes_smoke_kde STATIC
	smoke.cpp
	smoke.qrc
)
target_link_libraries(diogenes_smoke_kde PUBLIC
	Qt6::Widgets
	KF6::CoreAddons
	KF6::I18n
	KF6::ConfigCore
	KF6::ConfigWidgets
	KF6::XmlGui
	KF6::WidgetsAddons
	KF6::KIOCore
	KF6::KIOWidgets
	KF6::Archive
	KF6::JobWidgets
	KF6::Notifications
	KF6::Crash
	KF6::DBusAddons
	KF6::ColorScheme
	KF6::IconThemes
)

add_executable(diogenes-smoke-kde-cpp main.cpp)
target_link_libraries(diogenes-smoke-kde-cpp PRIVATE diogenes_smoke_kde)
