% Another title

```text
"Notice that in order to simplify the derivation of the filter, you can safely set the sample time T to 2."
?!

2-pole Butterworth filter

void getLPCoefficientsButterworth2Pole(const int samplerate,
    const double cutoff, double* const ax, double* const by)
{
    double PI      = 3.1415926535897932385;
    double sqrt2 = 1.4142135623730950488;

    double QcRaw  = (2 * PI * cutoff) / samplerate; // Find cutoff frequency in [0..PI]
    double QcWarp = tan(QcRaw); // Warp cutoff frequency

    double gain = 1 / (1+sqrt2/QcWarp + 2/(QcWarp*QcWarp));
    by[2] = (1 - sqrt2/QcWarp + 2/(QcWarp*QcWarp)) * gain;
    by[1] = (2 - 2 * 2/(QcWarp*QcWarp)) * gain;
    by[0] = 1;
    ax[0] = 1 * gain;
    ax[1] = 2 * gain;
    ax[2] = 1 * gain;
}

----------------------
Use it as:

double xv[3];
double yv[3];

void filter(double* samples, int count)
{
   double ax[3];
   double by[3];

   getLPCoefficientsButterworth2Pole(44100, 5000, ax, by);

   for (int i=0;i<count;i++)
   {
       xv[2] = xv[1]; xv[1] = xv[0];
       xv[0] = samples[i];
       yv[2] = yv[1]; yv[1] = yv[0];

       yv[0] =   (ax[0] * xv[0] + ax[1] * xv[1] + ax[2] * xv[2]
                    - by[1] * yv[0]
                    - by[2] * yv[1]);

       samples[i] = yv[0];
   }
}

Hint: use Kahan summation to reduce summation error?!

=========================================================

Different code snippet:

Order: slope: Q (per second order section)
2 : 12dB/Oct: 0.70710678117310
4 : 24dB/Oct: 0.54119610015281, 1.3065629649279
6 : 36dB/Oct: 0.51763809019918, 0.70710678117310, 1.93185165259695
8 : 48dB/Oct: 0.50979557910584, 0.60134488693689, 0.89997622316817, 2.56291544795338
10: 60dB/Oct: 0.50623256289151, 0.56116311880985, 0.7071067811731, 1.10134463226727, 3.19622661055023
---

// user variables
double Q, sampleRate, cutoffFreq;
int order;

// intermediate values
double normalizedFc = cutoffFreq/sampleRate;
double K = tan(M_PI * normalizedFc);
double W = K*K;
double invNorm = 1.0/ (1.0 + K / Q + W);

// coeffs
double a0 = W * invNorm;
double a1 = 2.0 * a0;
double a2 = a0;
double b1 = 2.0 * (W - 1.0) * invNorm;
double b2 = (1.0- K / Q + W) * invNorm;

```
