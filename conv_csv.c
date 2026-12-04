#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>

double get(double *x, size_t image_width, size_t image_height, int row,
           int col) {
    if (row < 0 || col < 0 || row >= image_height || col >= image_width) {
        return 0.0;
    } else {
        return x[row * image_width + col];
    }
}

int main(int argc, char *argv[]) {
    if (argc != 6) {
        fprintf(stderr, "usage: %s width height kernel_size valid threshold\n",
                argv[0]);
        return 1;
    }

    size_t width = strtoull(argv[1], NULL, 0);
    size_t height = strtoull(argv[2], NULL, 0);
    size_t kernel_size = strtoull(argv[3], NULL, 0);
    if (!(kernel_size & 1)) {
        fprintf(stderr, "Kernel size must be odd\n");
        return 1;
    }
    size_t valid = strtoull(argv[4], NULL, 0);
    double threshold = strtod(argv[5], NULL);

    double *image = calloc(width * height, sizeof(*image));
    size_t len = 0;
    double temp;
    while (scanf("%lf", &temp) == 1) {
        image[len++] = temp >= threshold ? 1.0 : 0.0;

        char c = getchar();
        if (c != ',') {
            break;
        }
    }

    int half_kernel = (int)kernel_size / 2;
    for (int kr = -((int)kernel_size / 2); kr <= (int)kernel_size / 2; kr++) {
        for (int kc = -((int)kernel_size / 2); kc <= (int)kernel_size / 2;
             kc++) {

            bool first = true;
            for (int i = 0; i < (int)height; i++) {
                for (int j = 0; j < (int)width; j++) {
                    if (valid) {
                        if (i - half_kernel < 0 || i + half_kernel >= height ||
                            j - half_kernel < 0 || j + half_kernel >= width) {
                            continue;
                        }
                    }

                    if (first) {
                        printf("%f", get(image, width, height, i + kr, j + kc));

                        first = false;
                    } else {
                        printf(",%f",
                               get(image, width, height, i + kr, j + kc));
                    }
                }
            }

            printf("\n");
        }
    }

    /* for (int i = 0; i < (int)height; i++) { */
    /*     for (int j = 0; j < (int)width; j++) { */
    /*         if (valid) { */
    /*             if (i - half_kernel < 0 || i + half_kernel >= height || */
    /*                 j - half_kernel < 0 || j + half_kernel >= width) { */
    /*                 continue; */
    /*             } */
    /*         } */

    /*         for (int kr = -((int)kernel_size / 2); kr <= (int)kernel_size /
     * 2; */
    /*              kr++) { */
    /*             for (int kc = -((int)kernel_size / 2); */
    /*                  kc <= (int)kernel_size / 2; kc++) { */
    /*                 printf("%f", get(image, width, height, i + kr, j + kc));
     */

    /*                 if (!(kr == (kernel_size / 2) && kc == (kernel_size /
     * 2))) { */
    /*                     printf(","); */
    /*                 } */
    /*             } */
    /*         } */

    /*         printf("\n"); */
    /*     } */
    /* } */
}
