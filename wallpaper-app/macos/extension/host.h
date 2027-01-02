// What the Swift side of the wallpaper extension calls: the scenes (macos/host, in Rust) and two private pieces of QuartzCore.
#import <QuartzCore/QuartzCore.h>
#include <notify.h>
#include <stdbool.h>
#include <stdint.h>

/// One running copy of a scene. A thread of its own draws it, and sleeps while there is nothing to draw. All calls may come from any thread.
typedef struct ScenePlayer ScenePlayer;

/// `library`: the scene's .dylib. `json`: its scene.json, for its color and default settings. In `folder` it keeps its last picture and, if it panics, the reason; their names begin with `name`.
ScenePlayer *_Nonnull player_new(const char *_Nonnull library, const char *_Nonnull json, const char *_Nonnull folder, const char *_Nonnull name);
/// Goes by what the app has saved in this file, or by the default settings without one. True if that is another way than before.
bool player_settings(ScenePlayer *_Nonnull, const char *_Nonnull file);
/// Whether it is still on trial with its extras, such as ray tracing. It has to be asked now and then while the scene draws: if the process ends before this has become false, they stay off at the next start.
bool player_trial(ScenePlayer *_Nonnull);
/// A CAMetalLayer, its size in pixels and how many of them make a point.
typedef struct { void *_Nonnull layer; uint32_t width, height; float density; } ScenePlace;
/// The layers to draw to. The scene is drawn for the first, and cut to the shape of the others. On return, the ones from before are no longer in use.
void player_windows(ScenePlayer *_Nonnull, const ScenePlace *_Nullable, size_t count);
/// The time of day here, which goes on from there. Counts only if the settings want the real one.
void player_clock(ScenePlayer *_Nonnull, float hour);
/// In sight and moving, or coming to rest. Both take two and a half seconds to get to. At rest it draws nothing.
void player_present(ScenePlayer *_Nonnull, bool moving);
/// Out of sight: draws nothing from now on.
void player_hide(ScenePlayer *_Nonnull);
/// Lets go of the scene and its memory. It loads again once it is to move, or on `player_wake`, and then needs its layers.
void player_doze(ScenePlayer *_Nonnull);
/// Loads the scene again though it is at rest.
void player_wake(ScenePlayer *_Nonnull);
/// It has come to rest with its picture complete, or nobody sees it.
bool player_rests(ScenePlayer *_Nonnull);
/// How many pictures a second the display shows.
void player_pace(ScenePlayer *_Nonnull, float screen);
/// Writes what it shows in the first layer just now as BGRA, stretched to that size, `row` bytes from one line to the next. False if that takes more than `patience` seconds, as while it loads.
bool player_picture(ScenePlayer *_Nonnull, uint32_t width, uint32_t height, uint8_t *_Nonnull bgra, size_t row, float patience);
/// Frames drawn so far.
uint64_t player_frames(ScenePlayer *_Nonnull);
/// What went wrong last, or an empty text.
void player_problem(ScenePlayer *_Nonnull, char *_Nonnull text, size_t size);
void player_free(ScenePlayer *_Nonnull);

/// A tree of layers that another process shows, here WallpaperAgent. Not public.
@interface CAContext : NSObject
@property (readonly) uint32_t contextId;
@property (strong, nullable) CALayer *layer;
+ (nullable instancetype)remoteContextWithOptions:(nullable NSDictionary *)options;
- (void)invalidate;
@end
