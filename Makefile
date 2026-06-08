prefix?=/usr

.PHONY: install

install:
	mkdir -pv "$(DESTDIR)$(prefix)/include"
	mkdir -pv "$(DESTDIR)$(prefix)/lib/pkgconfig"
	cp -v "include/orbital.h" "$(DESTDIR)$(prefix)/include"
	cp -v "target/$(HOST)/release/liborbital.a" "$(DESTDIR)$(prefix)/lib"
	if [ -f "target/$(HOST)/release/liborbital.so" ]; then \
		cp -v "target/$(HOST)/release/liborbital.so" "$(DESTDIR)$(prefix)/lib"; \
	fi
	cp -v "orbital.pc" "$(DESTDIR)$(prefix)/lib/pkgconfig/"
