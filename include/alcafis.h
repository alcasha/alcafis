#ifndef ALCAFIS_H
#define ALCAFIS_H

#include <stdint.h>

#ifdef _WIN32
#ifdef ALCAFIS_EXPORTS
#define ALCAFIS_API __declspec(dllexport)
#else
#define ALCAFIS_API __declspec(dllimport)
#endif
#else
#define ALCAFIS_API __attribute__((visibility("default")))
#endif

#ifdef __cplusplus
extern "C" {
#endif

/**
 * Performs a 1:1 fingerprint match between a probe and candidate ISO 19794-2:2005 template.
 * Returns similarity score (0.0..255.0) or -1.0 on error.
 */
ALCAFIS_API double match(
    const uint8_t *probe,
    int probeLen,
    const uint8_t *candidate,
    int candLen);

/**
 * Performs a 1:N fingerprint match against a candidate database.
 * Returns index of best match in `db` or -1 if none found. Writes score to `*resultScore`.
 */
ALCAFIS_API int match_one_many(
    const uint8_t *probe,
    int probeLen,
    const uint8_t **db,
    int *dbLens,
    int dbCount,
    uint8_t *resultScore);

/**
 * Performs an N:N cross-match across all templates in `db`.
 * `outScores` must have size at least `dbCount * dbCount`.
 */
ALCAFIS_API void match_many_many(
    uint8_t *outScores,
    const uint8_t **db,
    int *dbLens,
    int dbCount);

/**
 * Converts raw JPG/PNG image bytes into an ISO 19794-2:2005 binary template.
 * Returns heap-allocated buffer (free with `alcafis_free_bytes`) and sets `*outLen`.
 */
ALCAFIS_API uint8_t *image_to_iso(
    const uint8_t *imgData,
    int imgLen,
    int *outLen);

/**
 * Renders minutiae of an ISO template as an SVG string.
 * Free returned pointer with `alcafis_free_string`.
 */
ALCAFIS_API char *render_minutiae_svg(
    const uint8_t *isoData,
    int isoLen);

/**
 * Renders matched minutiae pairs between two ISO templates into `*outSvg1` and `*outSvg2`.
 * Returns 0 on success, -1 on error. Free both strings with `alcafis_free_string`.
 */
ALCAFIS_API int render_pairs_svg(
    const uint8_t *probeData,
    int probeLen,
    const uint8_t *candData,
    int candLen,
    char **outSvg1,
    char **outSvg2);

/**
 * Renders both minutiae and matched pairs into `*outSvg1` and `*outSvg2`.
 * Returns 0 on success, -1 on error. Free both strings with `alcafis_free_string`.
 */
ALCAFIS_API int render_all_svg(
    const uint8_t *probeData,
    int probeLen,
    const uint8_t *candData,
    int candLen,
    char **outSvg1,
    char **outSvg2);

ALCAFIS_API void alcafis_free_bytes(uint8_t *ptr, int len);
ALCAFIS_API void alcafis_free_string(char *ptr);

#ifdef __cplusplus
}
#endif

#endif // ALCAFIS_H
