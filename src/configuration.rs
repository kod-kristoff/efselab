// import os, subprocess, tempfile, sys

// import translation

use crate::{cli::options, taglexicon::TagLexicon, tagset::Tagset, wclexicon::WCLexicon};

#[derive(Debug)]
pub struct Configuration {
    skip_compile: bool,
    pub skip_generate: bool,
    build_python: bool,
    name: String,
    cc: String,
    cflags: Vec<String>,

    tagset: Option<Tagset>,
    lexicon: Option<TagLexicon>,
    feature_set: Option<String>,
    wclexicons: Vec<WCLexicon>,

    beam_size: u8,
    partial_hash_bits: u8,
    feat_hash_bits: u8,
    lexicon_hash_bits: u8,
    // use_unicode        : u8,
    n_train_fields: u8,
    n_tag_fields: u8,
}
impl Configuration {
    pub fn new(name_default: &str, args: options::Options) -> anyhow::Result<Self> {
        let options::Options {
            name,
            hash_bits,
            n_train_fields,
            beam_size,
            cc,
            cflags,
            skip_compile,
            skip_generate,
            python,
            ..
        } = args;
        let name = name.unwrap_or_else(|| name_default.into());
        let feat_hash_bits = hash_bits;
        let partial_hash_bits = feat_hash_bits;
        let lexicon_hash_bits = partial_hash_bits;
        // use_unicode = True
        let cflags: Vec<String> = cflags.split(' ').map(Into::into).collect();

        let build_python = python;

        // Only these values are (currently) supported
        if ![32, 64].contains(&hash_bits) {
            anyhow::bail!("`hash-bits` must be 32 or 64");
        }
        // assert partial_hash_bits in (32, 64)
        // assert feat_hash_bits in (32, 64)
        // assert lexicon_hash_bits == partial_hash_bits
        // assert use_unicode

        eprintln!("Building tagger...");
        Ok(Self {
            skip_compile,
            skip_generate,
            build_python,
            name,
            cc,
            cflags,
            tagset: None,
            lexicon: None,
            feature_set: None,
            wclexicons: Vec::new(),
            beam_size,
            partial_hash_bits,
            feat_hash_bits,
            lexicon_hash_bits,
            n_train_fields,
            n_tag_fields: n_train_fields,
        })
    }

    pub fn add_wclexicon(&mut self, wc_lexicon: WCLexicon) {
        self.wclexicons.push(wc_lexicon);
    }
    pub fn set_lexicon(&mut self, lexicon: TagLexicon) {
        self.lexicon = Some(lexicon);
    }

    pub fn set_tagset(&mut self, tagset: Tagset) {
        self.tagset = Some(tagset);
    }

    pub fn build(self) {
        if !self.skip_generate {
            self.generate(!self.skip_compile, false, true)
        }
        if self.build_python {
            self.generate(!self.skip_compile, true, !self.skip_generate)
        }
    }

    pub fn generate(&self, run_cc: bool, build_python: bool, generate_c: bool) {
        let filename = format!("{}{}.c", if build_python { "py" } else { "" }, self.name);
        if generate_c {
            // with open(filename, 'w') as f:
            eprintln!("Generating C code to {}...", filename);
            //     self.c_emit(f, build_python)
            //     f.flush()
        }
        if run_cc && !build_python {
            // command = [self.cc] + self.cflags + [
            //         '-I', os.path.realpath(os.path.dirname(sys.argv[0])),
            //         '-o', self.name, filename]
            // print(' '.join(command), file=sys.stderr)
            // subprocess.call(command)
        } else if run_cc && build_python {
            // from distutils.core import setup, Extension
            // tagger = Extension(
            //         self.name,
            //         sources = [filename],
            //         libraries = [],
            //         extra_compile_args = self.cflags,
            //         extra_link_args = [])
            // setup(name = self.name, ext_modules = [tagger],
            //       script_args = ['build_ext', '--inplace'])
        }
    }

    //     pub fn c_emit(self, f, build_python):
    //         pub fn c_include(filename):
    //             with open(os.path.join('c', filename)) as cf:
    //                 code = cf.read()
    //                 f.write(code)
    //
    //         f.write('''
    // #define N_TRAIN_FIELDS  %d
    // #define N_TAG_FIELDS    %d
    // #define BEAM_SIZE       %d
    // #define TAGGER_NAME     "%s"
    // #define PyInit_TAGGER_NAME PyInit_%s
    //
    // #include <stdint.h>
    //
    // typedef uint%d_t   partial_hash_t;
    // typedef uint%d_t   feat_hash_t;
    // typedef uint32_t   label;
    //
    // ''' % (self.n_train_fields, self.n_tag_fields, self.beam_size,
    //        self.name, self.name,
    //        self.partial_hash_bits, self.feat_hash_bits))
    //
    //         c_include('hash.c')
    //         c_include('headers.h')
    //
    //         translation.c_emit(f, self)
    //
    //         self.tagset.c_emit(f)
    //         if self.lexicon: self.lexicon.c_emit(f)
    //         for wcl in self.wclexicons: wcl.c_emit(f)
    //         self.feature_set.c_emit(f)
    //
    //         c_include('seq.c')
    //         c_include('search.c')
    //         c_include('tag.c')
    //         c_include('train.c')
    //         c_include('run.c')
    //         c_include('main.c')
    //         if build_python:
    //             c_include('pytagger.c')
}
