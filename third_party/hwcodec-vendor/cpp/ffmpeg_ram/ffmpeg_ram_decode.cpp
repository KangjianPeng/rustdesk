// https://github.com/FFmpeg/FFmpeg/blob/master/doc/examples/hw_decode.c
// https://github.com/FFmpeg/FFmpeg/blob/master/doc/examples/decode_video.c

extern "C" {
#include <libavcodec/avcodec.h>
#ifdef __ANDROID__
#include <libavcodec/bsf.h>
#endif
#include <libavutil/log.h>
#include <libavutil/opt.h>
#include <libavutil/pixdesc.h>
}

#include <memory>
#ifdef __ANDROID__
#include <cstring>
#endif
#include <stdbool.h>

#define LOG_MODULE "FFMPEG_RAM_DEC"
#include <log.h>
#include <util.h>

#ifdef _WIN32
#include <libavutil/hwcontext_d3d11va.h>
#endif

#include "common.h"
#include "system.h"

// #define CFG_PKG_TRACE

namespace {
typedef void (*RamDecodeCallback)(const void *obj, int width, int height,
                                  enum AVPixelFormat pixfmt,
                                  int linesize[AV_NUM_DATA_POINTERS],
                                  uint8_t *data[AV_NUM_DATA_POINTERS], int key);

class FFmpegRamDecoder {
public:
  AVCodecContext *c_ = NULL;
  AVBufferRef *hw_device_ctx_ = NULL;
  AVFrame *sw_frame_ = NULL;
  AVFrame *frame_ = NULL;
  AVPacket *pkt_ = NULL;
  bool hwaccel_ = true;

  std::string name_;
  AVHWDeviceType device_type_ = AV_HWDEVICE_TYPE_NONE;
  int thread_count_ = 1;
  RamDecodeCallback callback_ = NULL;
  DataFormat data_format_;

#ifdef CFG_PKG_TRACE
  int in_ = 0;
  int out_ = 0;
#endif

  FFmpegRamDecoder(const char *name, int device_type, int thread_count,
                   RamDecodeCallback callback) {
    this->name_ = name;
    this->device_type_ = (AVHWDeviceType)device_type;
    this->thread_count_ = thread_count;
    this->callback_ = callback;
  }

  ~FFmpegRamDecoder() {}

  void free_decoder() {
    if (frame_)
      av_frame_free(&frame_);
    if (pkt_)
      av_packet_free(&pkt_);
    if (sw_frame_)
      av_frame_free(&sw_frame_);
    if (c_)
      avcodec_free_context(&c_);
    if (hw_device_ctx_)
      av_buffer_unref(&hw_device_ctx_);

    frame_ = NULL;
    pkt_ = NULL;
    sw_frame_ = NULL;
    c_ = NULL;
    hw_device_ctx_ = NULL;
  }
  int reset() {
    if (name_.find("h264") != std::string::npos) {
      data_format_ = DataFormat::H264;
    } else if (name_.find("hevc") != std::string::npos) {
      data_format_ = DataFormat::H265;
    } else {
      LOG_ERROR(std::string("unsupported data format:") + name_);
      return -1;
    }
    free_decoder();
    const AVCodec *codec = NULL;
    hwaccel_ = device_type_ != AV_HWDEVICE_TYPE_NONE;
    int ret;
    if (!(codec = avcodec_find_decoder_by_name(name_.c_str()))) {
      LOG_ERROR(std::string("avcodec_find_decoder_by_name ") + name_ + " failed");
      return -1;
    }
    if (!(c_ = avcodec_alloc_context3(codec))) {
      LOG_ERROR(std::string("Could not allocate video codec context"));
      return -1;
    }

    c_->flags |= AV_CODEC_FLAG_LOW_DELAY;
    c_->thread_count =
        device_type_ != AV_HWDEVICE_TYPE_NONE ? 1 : thread_count_;
    c_->thread_type = FF_THREAD_SLICE;

    if (name_.find("qsv") != std::string::npos) {
      if ((ret = av_opt_set(c_->priv_data, "async_depth", "1", 0)) < 0) {
        LOG_ERROR(std::string("qsv set opt async_depth 1 failed"));
        return -1;
      }
      // https://github.com/FFmpeg/FFmpeg/blob/c6364b711bad1fe2fbd90e5b2798f87080ddf5ea/libavcodec/qsvdec.c#L932
      // for disable warning
      c_->pkt_timebase = av_make_q(1, 30);
    }

    if (hwaccel_) {
      ret =
          av_hwdevice_ctx_create(&hw_device_ctx_, device_type_, NULL, NULL, 0);
      if (ret < 0) {
        LOG_ERROR(std::string("av_hwdevice_ctx_create failed, ret = ") + av_err2str(ret));
        return -1;
      }
      c_->hw_device_ctx = av_buffer_ref(hw_device_ctx_);
#ifdef __linux__
      c_->get_format = get_hw_format;
#endif
      if (!check_support()) {
        LOG_ERROR(std::string("check_support failed"));
        return -1;
      }
      if (!(sw_frame_ = av_frame_alloc())) {
        LOG_ERROR(std::string("av_frame_alloc failed"));
        return -1;
      }
    }

    if (!(pkt_ = av_packet_alloc())) {
      LOG_ERROR(std::string("av_packet_alloc failed"));
      return -1;
    }

    if (!(frame_ = av_frame_alloc())) {
      LOG_ERROR(std::string("av_frame_alloc failed"));
      return -1;
    }

#ifdef __ANDROID__
    // MediaCodec needs the dimensions carried by the first access unit.
    if (is_mediacodec())
      return 0;
#endif
    if ((ret = avcodec_open2(c_, codec, NULL)) != 0) {
      LOG_ERROR(std::string("avcodec_open2 failed, ret = ") + av_err2str(ret));
      return -1;
    }
#ifdef CFG_PKG_TRACE
    in_ = 0;
    out_ = 0;
#endif

    return 0;
  }

  int decode(const uint8_t *data, int length, const void *obj) {
    int ret = -1;
#ifdef CFG_PKG_TRACE
    in_++;
    LOG_DEBUG(std::string("delay DI: in:") + in_ + " out:" + out_);
#endif

    if (!data || length <= 0) {
      LOG_ERROR(std::string("illegal decode parameter"));
      return -1;
    }
#ifdef __ANDROID__
    if (is_mediacodec() && !avcodec_is_open(c_)) {
      ret = av_new_packet(pkt_, length);
      if (ret < 0)
        return ret;
      std::memcpy(pkt_->data, data, length);
      ret = open_mediacodec();
      if (ret < 0) {
        av_packet_unref(pkt_);
        return ret;
      }
      return do_decode(obj);
    }
#endif
    pkt_->data = (uint8_t *)data;
    pkt_->size = length;
    ret = do_decode(obj);
    return ret;
  }

private:
#ifdef __ANDROID__
  bool is_mediacodec() const {
    return name_ == "h264_mediacodec" || name_ == "hevc_mediacodec";
  }

  int set_mediacodec_extradata() {
    const auto *filter = av_bsf_get_by_name("extract_extradata");
    if (!filter)
      return AVERROR_BSF_NOT_FOUND;
    AVBSFContext *bsf = nullptr;
    int ret = av_bsf_alloc(filter, &bsf);
    if (ret < 0)
      return ret;
    bsf->par_in->codec_type = AVMEDIA_TYPE_VIDEO;
    bsf->par_in->codec_id = c_->codec_id;
    AVPacket *packet = av_packet_clone(pkt_);
    if (!packet) {
      ret = AVERROR(ENOMEM);
    } else if ((ret = av_bsf_init(bsf)) == 0 &&
               (ret = av_bsf_send_packet(bsf, packet)) == 0 &&
               (ret = av_bsf_receive_packet(bsf, packet)) == 0) {
      size_t size = 0;
      const auto *data = av_packet_get_side_data(packet, AV_PKT_DATA_NEW_EXTRADATA, &size);
      if (!data || !size) {
        ret = AVERROR_INVALIDDATA;
      } else {
        av_freep(&c_->extradata);
        c_->extradata_size = 0;
        c_->extradata = (uint8_t *)av_mallocz(size + AV_INPUT_BUFFER_PADDING_SIZE);
        if (c_->extradata) {
          std::memcpy(c_->extradata, data, size);
          c_->extradata_size = static_cast<int>(size);
        } else {
          ret = AVERROR(ENOMEM);
        }
      }
    }
    av_packet_free(&packet);
    av_bsf_free(&bsf);
    return ret;
  }

  int open_mediacodec() {
    auto *parser = av_parser_init(c_->codec_id);
    if (!parser)
      return AVERROR(ENOMEM);
    parser->flags |= PARSER_FLAG_COMPLETE_FRAMES;
    uint8_t *parsed = nullptr;
    int size = 0;
    int ret = av_parser_parse2(parser, c_, &parsed, &size, pkt_->data, pkt_->size,
                               AV_NOPTS_VALUE, AV_NOPTS_VALUE, 0);
    c_->width = parser->width;
    c_->height = parser->height;
    av_parser_close(parser);
    if (ret < 0 || c_->width <= 0 || c_->height <= 0) {
      LOG_ERROR(std::string("Missing video dimensions for MediaCodec"));
      return AVERROR_INVALIDDATA;
    }
    // Pass the parameter sets as codec-specific data during configuration.
    ret = set_mediacodec_extradata();
    if (ret < 0) {
      LOG_ERROR(std::string("Missing or invalid MediaCodec parameter sets, ret = ") + av_err2str(ret));
      return ret;
    }
    ret = avcodec_open2(c_, c_->codec, nullptr);
    if (ret < 0) {
      LOG_ERROR(std::string("Opening MediaCodec failed, ret = ") + av_err2str(ret));
    }
    return ret;
  }
#endif

#ifdef __linux__
  static AVPixelFormat get_hw_format(AVCodecContext *ctx,
                                    const AVPixelFormat *formats) {
    if (!ctx->hw_device_ctx)
      return AV_PIX_FMT_NONE;
    auto *device = (AVHWDeviceContext *)ctx->hw_device_ctx->data;
    for (int i = 0;; i++) {
      const AVCodecHWConfig *config = avcodec_get_hw_config(ctx->codec, i);
      if (!config)
        break;
      if (!(config->methods & AV_CODEC_HW_CONFIG_METHOD_HW_DEVICE_CTX) ||
          config->device_type != device->type)
        continue;
      for (const AVPixelFormat *format = formats; *format != AV_PIX_FMT_NONE;
           format++) {
        if (*format == config->pix_fmt)
          return *format;
      }
    }
    // Let the caller select another decoder instead of receiving software frames.
    return AV_PIX_FMT_NONE;
  }
#endif

  int do_decode(const void *obj) {
    int ret;
    AVFrame *tmp_frame = NULL;
    ret = avcodec_send_packet(c_, pkt_);
    if (ret < 0) {
      LOG_ERROR(std::string("avcodec_send_packet failed, ret = ") + av_err2str(ret));
      goto _exit;
    }
    for (auto start = util::now(); util::elapsed_ms(start) < ENCODE_TIMEOUT_MS;) {
      if ((ret = avcodec_receive_frame(c_, frame_)) != 0) {
        // The packet was accepted; a delayed frame is not a decode error.
        if (ret == AVERROR(EAGAIN)) {
          ret = 0;
        } else {
          LOG_ERROR(std::string("avcodec_receive_frame failed, ret = ") + av_err2str(ret));
        }
        goto _exit;
      }

      if (hwaccel_) {
        if (!frame_->hw_frames_ctx) {
          LOG_ERROR(std::string("hw_frames_ctx is NULL"));
          ret = AVERROR(EINVAL);
          goto _exit;
        }
        if ((ret = av_hwframe_transfer_data(sw_frame_, frame_, 0)) < 0) {
          LOG_ERROR(std::string("av_hwframe_transfer_data failed, ret = ") +
                    av_err2str(ret));
          goto _exit;
        }

        tmp_frame = sw_frame_;
      } else {
        tmp_frame = frame_;
      }
#ifdef CFG_PKG_TRACE
      out_++;
      LOG_DEBUG(std::string("delay DO: in:") + in_ + " out:" + out_);
#endif
#if FF_API_FRAME_KEY
      int key_frame = frame_->flags & AV_FRAME_FLAG_KEY;
#else
      int key_frame = frame_->key_frame;
#endif

      callback_(obj, tmp_frame->width, tmp_frame->height,
                (AVPixelFormat)tmp_frame->format, tmp_frame->linesize,
                tmp_frame->data, key_frame);
    }
  _exit:
    av_packet_unref(pkt_);
    return ret;
  }

  bool check_support() {
#ifdef _WIN32
    if (device_type_ == AV_HWDEVICE_TYPE_D3D11VA) {
      if (!c_->hw_device_ctx) {
        LOG_ERROR(std::string("hw_device_ctx is NULL"));
        return false;
      }
      AVHWDeviceContext *deviceContext =
          (AVHWDeviceContext *)hw_device_ctx_->data;
      if (!deviceContext) {
        LOG_ERROR(std::string("deviceContext is NULL"));
        return false;
      }
      AVD3D11VADeviceContext *d3d11vaDeviceContext =
          (AVD3D11VADeviceContext *)deviceContext->hwctx;
      if (!d3d11vaDeviceContext) {
        LOG_ERROR(std::string("d3d11vaDeviceContext is NULL"));
        return false;
      }
      ID3D11Device *device = d3d11vaDeviceContext->device;
      if (!device) {
        LOG_ERROR(std::string("device is NULL"));
        return false;
      }
      std::unique_ptr<NativeDevice> native_ = std::make_unique<NativeDevice>();
      if (!native_) {
        LOG_ERROR(std::string("Failed to create native device"));
        return false;
      }
      if (!native_->Init(0, (ID3D11Device *)device, 0)) {
        LOG_ERROR(std::string("Failed to init native device"));
        return false;
      }
      if (!native_->support_decode(data_format_)) {
        LOG_ERROR(std::string("Failed to check support ") + name_);
        return false;
      }
      return true;
    } else {
      return true;
    }
#else
    return true;
#endif
  }
};

} // namespace

extern "C" void ffmpeg_ram_free_decoder(FFmpegRamDecoder *decoder) {
  try {
    if (!decoder)
      return;
    decoder->free_decoder();
    delete decoder;
    decoder = NULL;
  } catch (const std::exception &e) {
    LOG_ERROR(std::string("ffmpeg_ram_free_decoder exception:") + e.what());
  }
}

extern "C" FFmpegRamDecoder *
ffmpeg_ram_new_decoder(const char *name, int device_type, int thread_count,
                       RamDecodeCallback callback) {
  FFmpegRamDecoder *decoder = NULL;
  try {
    decoder = new FFmpegRamDecoder(name, device_type, thread_count, callback);
    if (decoder) {
      if (decoder->reset() == 0) {
        return decoder;
      }
    }
  } catch (std::exception &e) {
    LOG_ERROR(std::string("new decoder exception:") + e.what());
  }
  if (decoder) {
    decoder->free_decoder();
    delete decoder;
    decoder = NULL;
  }
  return NULL;
}

extern "C" int ffmpeg_ram_decode(FFmpegRamDecoder *decoder, const uint8_t *data,
                                 int length, const void *obj) {
  try {
    int ret = decoder->decode(data, length, obj);
    if (DataFormat::H265 == decoder->data_format_ && util_decode::has_flag_could_not_find_ref_with_poc()) {
      return HWCODEC_ERR_HEVC_COULD_NOT_FIND_POC;
    } else {
      return ret == 0 ? HWCODEC_SUCCESS : HWCODEC_ERR_COMMON;
    }
  } catch (const std::exception &e) {
    LOG_ERROR(std::string("ffmpeg_ram_decode exception:") + e.what());
  }
  return HWCODEC_ERR_COMMON;
}
