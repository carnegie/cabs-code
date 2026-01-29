% TPC5 Information

To install HDF5 on Mac via Homebrew:

    brew install homebrew/science/hdf5




-----------

TPC5 Format
===========


List the contents of a HDF5 file:

    h5dump -n <file>

If <file> is a valid HDF5 file, this command lists its contents in a way
reminiscent of a directory structure, with entries labeled either 'group' or
'dataset'. The former refers to the equivalent of directories, the latter to
the equivalent of files.

Example:
    dataset    /measurements/00000001/channels/00000001/blocks/00000001/raw

The datasets labeled 'raw' contain the entire digitized dataset at full
sample rate. The datasets labeled 'data@128', etc. are subsampled copies of
that same data, used for faster display. Unlike the rawdata, which just
contains the original samples, the subsampled copies have three rows,
containing minimum, maximum, and mean values for a certain chunk of rawdata.
For further processing, only the 'raw' datasets are of importance.

A full digitizer run may have 13 channels, numbered from 00000001 to 00000013.
Their meaning is:

number    name      description                                SEED
00000001  TIME      time code                                  ATC
00000002  SPMV      short-period, medium gain, vertical        SLZ
00000003  SPMNS                                North-South     SLN
00000004  SPMEW                                East-West       SLE
00000005  SPHV                    high gain,   vertical        SHZ
00000006  SPHNS                                North-South     SHN
00000007  SPHEW                                East-West       SHE
00000008  LPMV      long period,  medium gain  vertical        BLZ
00000009  LPMNS                                North-South     BLN
00000010  LPMEW                                East-West       BLE
00000011  LPHV                    high gain    vertical        BHZ
00000012  LPHNS                                North-South     BHN
00000013  LPHEW                                East-West       BHE




----

Useful h5dump options:
     -o F, --output=F     Output raw data into file F
     -b B, --binary=B     Binary file output, of form B
     -d P, --dataset=P    Print the specified dataset

  3) Saving dataset 'dset' in file quux.h5 to binary file 'out.bin'
        using a little-endian type

      h5dump -d /dset -b LE -o out.bin quux.h5


Subsetting Options
------------------

Many HDF5 tools, including `h5dump` offer subsetting options to select only
part of a dataset. In HDF5 lingo this refers to performing a 'hyperslab'
selection by specifying one or more of the following parameters:

    -s START,  --start=START    Offset of start of subsetting selection
    -S STRIDE, --stride=STRIDE  Hyperslab stride
    -c COUNT,  --count=COUNT    Number of blocks to include in selection
    -k BLOCK,  --block=BLOCK    Size of block in hyperslab

If not all of these parameters are specified, START defaults to 0, while
the other three parameters default to 1. Some subsetting examples:

    -c 2000          Selects first 2000 samples of dataset.
    -s 2000 -c 2000  Selects next 2000 samples, skipping the first 2000.

Since TPC5 datasets are just single-channel time series, hence strictly
one-dimensional, specifying a STRIDE or BLOCK size other than the default
of 1 seems not particularly useful for TPC5 files.


h5dump -d /measurements/00000001/channels/00000001/blocks/00000001/raw -c 2000 -b BE -o dump CUS-38-10Febto23Apr1974.tpc5

-----

TPC5 files store samples as unsigned 16-bit integers (a.k.a. unsigned short,
uint16) in little-endian word order. The endianess may be altered through
h5dump, but the 16-bit unsigned integer format remains.




