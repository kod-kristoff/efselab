#!/usr/bin/env python3
from distutils.core import setup, Extension
from Cython.Build import cythonize

fasthash = Extension(
    name='fasthash',
    sources=['fasthash.c'],
    libraries=[],
    extra_compile_args=['-Wall'],
    extra_link_args=[],
)

lemmatize = Extension(
    name="lemmatize",
    sources=["lemmatize.pyx"],
)

setup(
    name='efselab',
    ext_modules=cythonize([lemmatize, fasthash]),
)
