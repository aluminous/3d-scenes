// What the Swift side of the wallpaper extension calls: the scenes (macos/host, in Rust) and two private pieces of QuartzCore.
#import <QuartzCore/QuartzCore.h>
#include <stdbool.h>
#include <stdint.h>

/// One running copy of a scene. A thread of its own draws it, and sleeps while there is nothing to draw. All calls may come from any thread.
typedef struct ScenePlayer ScenePlayer;

/// `library`: the scene's .dylib. `json`: its scene.json, for its color and default settings. In `folder` it keeps its last picture and, if it panics, the reason; their names begin with `name`.
ScenePlayer *_Nonnull player_new(const char *_Nonnull library, const char *_Nonnull json, const char *_Nonnull folder, const char *_Nonnull name, float fps);
/// The layer to draw to, its size in pixels and how many of them make a point. Null takes it away. On return, the old one is no longer in use.
void player_window(ScenePlayer *_Nonnull, CAMetalLayer *_Nullable, uint32_t width, uint32_t height, float density);
/// The time of day, which goes on from there.
void player_clock(ScenePlayer *_Nonnull, float hour);
/// In sight and moving, or coming to rest over two and a half seconds. At rest it draws nothing.
void player_present(ScenePlayer *_Nonnull, bool moving);
/// Out of sight: draws nothing from now on.
void player_hide(ScenePlayer *_Nonnull);
/// How many pictures a second the display shows.
void player_pace(ScenePlayer *_Nonnull, float screen);
/// Writes what it shows just now as BGRA, `row` bytes from one line to the next. False if that takes more than `patience` seconds, as while it loads.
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
