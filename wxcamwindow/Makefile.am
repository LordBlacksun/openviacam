noinst_HEADERS = camwindow.h capturethread.h visiblenormroi.h wxnormroi.h

noinst_LTLIBRARIES = libwxcamwindow.la

libwxcamwindow_la_SOURCES = camwindow.cpp capturethread.cpp visiblenormroi.cpp \
	wxnormroi.cpp

# OpenViacam (F1): capturethread.cpp writes to the log (simplelog).
AM_CPPFLAGS = -I$(top_srcdir)/creavision -I$(top_srcdir)/simplelog

libwxcamwindow_la_LIBADD = $(top_builddir)/creavision/libcreavision.la
