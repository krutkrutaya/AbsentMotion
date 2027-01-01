#ifndef AM_IOS_H
#define AM_IOS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

uint64_t am_ios_init(int32_t backend_raw, uint32_t width, uint32_t height, float scale_factor);
bool am_ios_destroy(uint64_t handle);
bool am_ios_is_failed(uint64_t handle);
bool am_ios_resize(uint64_t handle, uint32_t width, uint32_t height, float scale_factor);
void am_ios_trim(uint64_t handle);
int32_t am_ios_set_scene(uint64_t handle, const char *xml_ptr);
bool am_ios_render_frame(uint64_t handle, int32_t time_ms, uint8_t *out_rgba, size_t out_len);
bool am_ios_export(uint64_t handle, const char *scene_xml_ptr, const char *out_path_ptr, int32_t time_ms);

#ifdef __cplusplus
}
#endif

#endif /* AM_IOS_H */
