// Test executable only. Attach to this game's Metal drawables before presentation.
// Keep the callbacks off the game's thread and never retain the drawable.
#import <AppKit/AppKit.h>
#import <QuartzCore/CAMetalLayer.h>
#import <QuartzCore/CABase.h>
#import <Metal/Metal.h>
#import <objc/runtime.h>
#import <stdio.h>
#import <stdlib.h>

@interface RainharpDisplay : NSObject
@end

@implementation RainharpDisplay
+ (void)load {
    const char *path = getenv("RAINHARP_DISPLAY");
    if (!path) return;
    FILE *log = fopen(path, "w");
    if (!log) {
        perror("fix: choose a writable RAINHARP_DISPLAY file");
        return;
    }
    // Window visibility events share the presentation timebase. Keep
    // them separate from timestamps so older captures still compare.
    NSNotificationCenter *events = NSNotificationCenter.defaultCenter;
    for (NSNotificationName name in @[NSWindowDidChangeOcclusionStateNotification,
                                      NSWindowDidBecomeKeyNotification, NSWindowDidResignKeyNotification]) {
        [events addObserverForName:name object:nil queue:NSOperationQueue.mainQueue
                       usingBlock:^(NSNotification *event) {
            NSWindow *window = event.object;
            fprintf(stderr, "window %.9f %ld %s visible=%d key=%d\n",
                    CACurrentMediaTime(), (long)window.windowNumber, event.name.UTF8String,
                    !!(window.occlusionState & NSWindowOcclusionStateVisible), window.isKeyWindow);
        }];
    }
    Method next = class_getInstanceMethod(CAMetalLayer.class, @selector(nextDrawable));
    id<CAMetalDrawable> (*original)(id, SEL) = (void *)method_getImplementation(next);
    IMP observed = imp_implementationWithBlock(^id<CAMetalDrawable>(CAMetalLayer *layer) {
        id<CAMetalDrawable> frame = original(layer, @selector(nextDrawable));
        NSUInteger w = frame.texture.width, h = frame.texture.height;
        [frame addPresentedHandler:^(id<MTLDrawable> item) {
            fprintf(log, "%.9f %lu %lu %lu\n", item.presentedTime,
                    (unsigned long)w, (unsigned long)h, (unsigned long)item.drawableID);
        }];
        return frame;
    });
    method_setImplementation(next, observed);
}
@end
