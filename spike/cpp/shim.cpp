// Signalsmith Stretch を Rust から呼ぶための薄い窓口
#include "signalsmith-stretch/signalsmith-stretch.h"
#include <new>
using S = signalsmith::stretch::SignalsmithStretch<float>;
extern "C" {
S *ss_new(int block, int interval) {
    S *s = new (std::nothrow) S(1);
    if (s) s->configure(1, block, interval, false);
    return s;
}
void ss_free(S *s) { delete s; }
int ss_latency(const S *s) { return s->inputLatency() + s->outputLatency(); }
void ss_set(S *s, float pitch, float formant) {
    s->setTransposeFactor(pitch);
    s->setFormantFactor(formant, true);
}
void ss_process(S *s, const float *in, float *out, int n) {
    const float *i[1] = {in};
    float *o[1] = {out};
    s->process(i, n, o, n);
}
}
