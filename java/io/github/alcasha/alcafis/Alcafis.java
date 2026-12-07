package io.github.alcasha.alcafis;

public class Alcafis {
    static {
        System.loadLibrary("alcafis");
    }

    /** 1:1 fingerprint match. Returns similarity score or -1.0 on error. */
    public static native double match(byte[] probeIso, byte[] candidateIso);

    /** 1:N fingerprint match. Returns best match index or -1. resultScore[0] receives score (0..255). */
    public static native int matchOneMany(byte[] probeIso, byte[][] dbIso, byte[] resultScore);

    /** N:N fingerprint match. Returns flat byte array of size N * N. */
    public static native byte[] matchManyMany(byte[][] dbIso);

    /** Convert raw JPG/PNG image bytes into an ISO 19794-2:2005 template. */
    public static native byte[] imageToIso(byte[] imageBytes);

    /** Render minutiae of an ISO template as an SVG string. */
    public static native String renderMinutiae(byte[] isoTemplate);

    /** Render matched minutiae pairs between two ISO templates. Returns [svg1, svg2]. */
    public static native String[] renderPairs(byte[] probeIso, byte[] candidateIso);

    /** Render both minutiae and matched pairs between two ISO templates. Returns [svg1, svg2]. */
    public static native String[] renderAll(byte[] probeIso, byte[] candidateIso);
}
