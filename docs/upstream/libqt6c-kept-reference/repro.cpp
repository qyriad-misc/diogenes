// A path item is added through libqt6c's generated C function, the skeleton is loaded, and the item is read.
//
// Built with libqt6c's own src/extras-kconfig/libkcoreconfigskeleton.cpp and nothing else of the library.
// The defines are those at the top of that file; its header wants them.
#include <QCoreApplication>
#include <QVariant>
#include <KCoreConfigSkeleton>
#include <cstdio>
#include <cstring>

#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemBool
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemDateTime
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemDouble
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemEnum
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemEnum__Choice
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemInt
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemIntList
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemLongLong
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemPassword
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemPath
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemPathList
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemPoint
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemPointF
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemProperty
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemRect
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemRectF
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemSize
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemSizeF
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemString
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemStringList
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemUInt
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemULongLong
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemUrl
#define WORKAROUND_INNER_CLASS_DEFINITION_KCoreConfigSkeleton__ItemUrlList
#include "libkcoreconfigskeleton.hpp"

static libqt_string text(const char* characters) {
    return libqt_string{strlen(characters), characters};
}

int main(int argc, char** argv) {
    QCoreApplication app(argc, argv);

    KCoreConfigSkeleton* skeleton = KCoreConfigSkeleton_New();
    KCoreConfigSkeleton_SetCurrentGroup(skeleton, text("General"));

    // The item keeps a reference to its second argument. Here that is a local of the wrapper.
    KCoreConfigSkeleton__ItemPath* item = KCoreConfigSkeleton_AddItemPath(skeleton, text("Folder"), text("as it was given"));
    std::puts("added");

    // Writes the stored value, or the default, through that reference.
    KCoreConfigSkeleton_Load(skeleton);
    std::puts("loaded");

    // Reads through it. `value()` is inline in KConfig's header, so this read is in code that the sanitizer
    // instruments; the writes of `load()` are inside KConfig's library, which it does not see.
    const QString value = item->value();
    std::printf("the item says: \"%s\"\n", value.toUtf8().constData());
    return 0;
}
