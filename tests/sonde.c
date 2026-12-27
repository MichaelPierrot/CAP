// Mac uniquement. Aucun composant de cette sonde n’entre dans les paquets livrés.
#include <libproc.h>
#include <mach/mach_time.h>
#include <stdint.h>
#include <time.h>
#include <unistd.h>
#include <stdlib.h>
#include <fcntl.h>
#include <string.h>
#include <stdio.h>
#include <sys/resource.h>

int mesurer(int pid, uint64_t *v) {
    struct rusage_info_v4 s = {0};
    if (proc_pid_rusage(pid, RUSAGE_INFO_V4, (rusage_info_t *)&s)) return -1;
    mach_timebase_info_data_t ratio;
    if (mach_timebase_info(&ratio) != KERN_SUCCESS || !ratio.denom) return -1;
    v[0] = clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW);
    v[1] = ((__uint128_t)s.ri_user_time + s.ri_system_time) * ratio.numer / ratio.denom;
    v[2] = s.ri_resident_size;
    v[3] = s.ri_phys_footprint;
    v[4] = ((__uint128_t)s.ri_child_user_time + s.ri_child_system_time) * ratio.numer / ratio.denom;
    return 0;
}
#ifndef BIBLIOTHEQUE
// Premier appel de lecture transmis sans modification. Les deux appels
// supplémentaires postérieurs au rendu servent uniquement de marqueurs.
int main(int argc, char **argv) {
    const char *original = getenv("CAP_SONDE_RELAIS");
    const char *trace = getenv("CAP_SONDE_TRACE");
    if (!original || !trace || argc!=3 || strcmp(argv[1],"v1") || strcmp(argv[2],"lire")) return 1;
    int fd = open(trace, O_APPEND | O_CREAT | O_WRONLY | O_NOFOLLOW, 0600);
    uint64_t v[5];
    if (fd<0 || mesurer(getppid(),v)) return 2;
    off_t position = lseek(fd,0,SEEK_END);
    if (position<0 || write(fd,v,sizeof v)!=sizeof v || close(fd)) return 3;
    if (position) {puts("{}"); return 0;}
    execv(original,argv);
    return 4;
}
#endif
