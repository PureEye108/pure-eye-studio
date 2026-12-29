// Small C interface to LibRaw, used by src/raw.rs.
#include "libraw/libraw.h"
#include <cstring>
#include <new>
#include <cstdlib>
#include <vector>
#include "vc5_decoder.h"

static void *take(size_t n) { return std::malloc(n); }
static void give(void *p) { std::free(p); }
// LibRaw reads everything of a GoPro .gpr file but the picture itself. That part comes from GoPro's own free decoder (VC-5).
class Reader : public LibRaw {
public:
  void gpr() { libraw_decoder_info_t i; if (get_decoder_info(&i) == LIBRAW_SUCCESS && i.decoder_name && strstr(i.decoder_name, "vc5_dng")) load_raw = static_cast<void (LibRaw::*)()>(&Reader::vc5); }
private:
  void vc5() {
    auto &u = libraw_internal_data.unpacker_data; auto *in = libraw_internal_data.internal_data.input;
    INT64 at = u.data_offset, all = in->size(); if (at <= 0 || at >= all) throw LIBRAW_EXCEPTION_IO_CORRUPT;
    // one tile: the place of the data stands behind "tile_offset" when there are tiles
    for (unsigned i = 0; i < libraw_internal_data.identify_data.tiff_nifds && i < LIBRAW_IFD_MAXCOUNT; i++) { auto &t = tiff_ifd[i]; if (t.comp == 9 && t.offset > 0) { at = t.offset; if (t.bytes > 0) { INT64 z = at + t.bytes; if (z < all) all = z; }; } }
    std::vector<unsigned char> d((size_t)(all - at) + 64); in->seek(at, SEEK_SET); if (in->read(d.data(), 1, (size_t)(all - at)) <= 0) throw LIBRAW_EXCEPTION_IO_EOF;
    vc5_decoder_parameters q; vc5_decoder_parameters_set_default(&q); q.mem_alloc = take; q.mem_free = give;
    bool gb = FC(0, 0) == 1 || FC(0, 0) == 3, deep = imgdata.color.maximum > 4095;
    q.pixel_format = gb ? (deep ? VC5_DECODER_PIXEL_FORMAT_GBRG_14 : VC5_DECODER_PIXEL_FORMAT_GBRG_12) : (deep ? VC5_DECODER_PIXEL_FORMAT_RGGB_14 : VC5_DECODER_PIXEL_FORMAT_RGGB_12);
    gpr_buffer a = {d.data(), (size_t)(all - at)}, b = {nullptr, 0};
    CODEC_ERROR e = vc5_decoder_process(&q, &a, &b, nullptr); size_t w = imgdata.sizes.raw_width, h = imgdata.sizes.raw_height;
    if (e != CODEC_ERROR_OKAY || !b.buffer || b.size < w * h * 2) { give(b.buffer); throw LIBRAW_EXCEPTION_IO_CORRUPT; }
    memcpy(imgdata.rawdata.raw_image, b.buffer, w * h * 2); give(b.buffer);
  }
};

struct PpvInfo {
  int width, height, flip, thumbs, iso, year_unused;
  float shutter, aperture, focal;
  long long time;
  double lat, lon;
  int has_gps;
  char make[64], model[64], lens[128];
};
struct PpvThumb { int width, height, jpeg; };

extern "C" {
void *ppv_open(const unsigned char *data, size_t len, int *err) {
  Reader *r = new (std::nothrow) Reader();
  if (!r) { *err = -1; return nullptr; }
  *err = r->open_buffer((void *)data, len);
  if (*err) { delete r; return nullptr; }
  r->gpr();
  return (LibRaw *)r;
}
void ppv_close(void *h) { delete (LibRaw *)h; }

void ppv_info(void *h, PpvInfo *o) {
  LibRaw *r = (LibRaw *)h;
  auto &d = r->imgdata;
  memset(o, 0, sizeof *o);
  o->width = d.sizes.width; o->height = d.sizes.height; o->flip = d.sizes.flip;
  o->thumbs = d.thumbs_list.thumbcount;
  o->iso = (int)d.other.iso_speed; o->shutter = d.other.shutter; o->aperture = d.other.aperture; o->focal = d.other.focal_len;
  o->time = (long long)d.other.timestamp;
  strncpy(o->make, d.idata.make, 63); strncpy(o->model, d.idata.model, 63); strncpy(o->lens, d.lens.Lens, 127);
  auto &g = d.other.parsed_gps;
  if (g.gpsparsed && (g.latitude[0] || g.longitude[0])) {
    o->has_gps = 1;
    o->lat = g.latitude[0] + g.latitude[1] / 60.0 + g.latitude[2] / 3600.0; if (g.latref == 'S') o->lat = -o->lat;
    o->lon = g.longitude[0] + g.longitude[1] / 60.0 + g.longitude[2] / 3600.0; if (g.longref == 'W') o->lon = -o->lon;
  }
}
void ppv_thumb_info(void *h, int i, PpvThumb *o) {
  auto &t = ((LibRaw *)h)->imgdata.thumbs_list.thumblist[i];
  o->width = t.twidth; o->height = t.theight;
  o->jpeg = t.tformat == LIBRAW_INTERNAL_THUMBNAIL_JPEG;
}
// Unpacks preview i. kind: 1 JPEG bytes, 2 RGB pixels.
int ppv_thumb(void *h, int i, const unsigned char **p, size_t *len, int *w, int *ht, int *kind) {
  LibRaw *r = (LibRaw *)h;
  int e = i < 0 ? r->unpack_thumb() : r->unpack_thumb_ex(i);
  if (e) return e;
  auto &t = r->imgdata.thumbnail;
  *p = (const unsigned char *)t.thumb; *len = t.tlength; *w = t.twidth; *ht = t.theight;
  *kind = t.tformat == LIBRAW_THUMBNAIL_JPEG ? 1 : (t.tformat == LIBRAW_THUMBNAIL_BITMAP && t.tcolors == 3) ? 2 : 0;
  return *kind ? 0 : -2;
}
// Develops the sensor data to 8 bit sRGB. Free the result with ppv_free.
int ppv_develop(void *h, int half, unsigned char **p, int *w, int *ht) {
  LibRaw *r = (LibRaw *)h;
  auto &o = r->imgdata.params;
  o.use_camera_wb = 1; o.output_color = 1; o.output_bps = 8; o.half_size = half; o.no_auto_bright = 1;
  o.gamm[0] = 1 / 2.4; o.gamm[1] = 12.92; o.user_qual = 3; o.highlight = 0;
  int e = r->unpack(); if (e) return e;
  e = r->dcraw_process(); if (e) return e;
  libraw_processed_image_t *m = r->dcraw_make_mem_image(&e);
  if (!m) return e ? e : -1;
  if ((m->colors != 3 && m->colors != 1) || m->bits != 8) { LibRaw::dcraw_clear_mem(m); return -3; }
  *w = m->width; *ht = m->height;
  size_t n = (size_t)m->width * m->height * 3;
  *p = (unsigned char *)malloc(n); if (*p) { if (m->colors == 3) memcpy(*p, m->data, n); else for (size_t i = 0; i < n; i++) (*p)[i] = m->data[i / 3]; }
  LibRaw::dcraw_clear_mem(m);
  return *p ? 0 : -1;
}
void ppv_free(unsigned char *p) { free(p); }
}

// The untouched sensor numbers, for the RAW editor (src/develop/sensor.rs).
struct PdSensor {
  int width, height, flip, filters, colors, crop_x, crop_y, crop_w, crop_h, maximum;
  float black[4], cam_mul[4], rgb_cam[3][4], cam_xyz[4][3];
};
extern "C" {
// Copies the CFA picture (width*height numbers) into *p. Free it with ppv_free.
int pd_sensor(void *h, PdSensor *o, unsigned short **p) {
  LibRaw *r = (LibRaw *)h; *p = nullptr; memset(o, 0, sizeof *o);
  int e = r->unpack(); if (e) return e;
  auto &d = r->imgdata; auto &s = d.sizes; auto &c = d.color;
  if (!d.rawdata.raw_image || d.idata.filters < 1000 || d.idata.colors != 3) return 1000; // not a normal Bayer sensor
  int w = s.width, ht = s.height; if (w < 16 || ht < 16) return 1001;
  o->width = w; o->height = ht; o->flip = s.flip; o->filters = (int)d.idata.filters; o->colors = 3; o->maximum = c.maximum;
  auto &k = s.raw_inset_crops[0];
  if (k.cwidth && k.cwidth != 0xffff && k.cheight && k.cleft != 0xffff && k.ctop != 0xffff) {
    int x = (int)k.cleft - s.left_margin, y = (int)k.ctop - s.top_margin;
    if (x >= 0 && y >= 0 && x + k.cwidth <= w && y + k.cheight <= ht && k.cwidth * 2 > w) { o->crop_x = x; o->crop_y = y; o->crop_w = k.cwidth; o->crop_h = k.cheight; }
  }
  float pat = 0; unsigned pn = c.cblack[4] * c.cblack[5];
  for (unsigned i = 0; i < pn && i < 4096; i++) pat += c.cblack[6 + i]; if (pn) pat /= pn;
  for (int i = 0; i < 4; i++) { o->black[i] = c.black + c.cblack[i] + pat; o->cam_mul[i] = c.cam_mul[i]; for (int j = 0; j < 3; j++) { o->rgb_cam[j][i] = c.rgb_cam[j][i]; o->cam_xyz[i][j] = c.cam_xyz[i][j]; } }
  if (o->cam_mul[0] <= 0 || o->cam_mul[2] <= 0) for (int i = 0; i < 4; i++) o->cam_mul[i] = c.pre_mul[i];
  if (o->cam_mul[1] <= 0) o->cam_mul[1] = 1; if (o->cam_mul[3] <= 0) o->cam_mul[3] = o->cam_mul[1];
  *p = (unsigned short *)malloc((size_t)w * ht * 2); if (!*p) return -1;
  int pitch = s.raw_pitch / 2;
  for (int y = 0; y < ht; y++) memcpy(*p + (size_t)y * w, d.rawdata.raw_image + (size_t)(y + s.top_margin) * pitch + s.left_margin, (size_t)w * 2);
  return 0;
}
// Every other kind of sensor: LibRaw joins the colours, the result stays linear in the camera's own colours, 16 bit.
int pd_linear(void *h, PdSensor *o, unsigned short **p) {
  LibRaw *r = (LibRaw *)h; *p = nullptr; memset(o, 0, sizeof *o);
  auto &q = r->imgdata.params; q.use_camera_wb = 1; q.output_color = 0; q.output_bps = 16; q.no_auto_bright = 1; q.gamm[0] = 1; q.gamm[1] = 1; q.user_qual = 3; q.highlight = 0; q.user_flip = 0;
  int e = r->unpack(); if (e) return e; e = r->dcraw_process(); if (e) return e;
  libraw_processed_image_t *m = r->dcraw_make_mem_image(&e); if (!m) return e ? e : -1;
  if (m->colors != 3 || m->bits != 16) { LibRaw::dcraw_clear_mem(m); return -3; }
  auto &c = r->imgdata.color; o->width = m->width; o->height = m->height; o->colors = 3; o->maximum = 65535; o->flip = r->imgdata.sizes.flip;
  for (int i = 0; i < 4; i++) { o->cam_mul[i] = c.cam_mul[i]; for (int j = 0; j < 3; j++) { o->rgb_cam[j][i] = c.rgb_cam[j][i]; o->cam_xyz[i][j] = c.cam_xyz[i][j]; } }
  if (o->cam_mul[1] <= 0) for (int i = 0; i < 4; i++) o->cam_mul[i] = 1;
  size_t n = (size_t)m->width * m->height * 6; *p = (unsigned short *)malloc(n); if (*p) memcpy(*p, m->data, n);
  LibRaw::dcraw_clear_mem(m); return *p ? 0 : -1;
}
}
