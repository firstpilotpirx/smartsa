package com.example.shop.settings;

import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Component;

// source: invented
@Component
public class ArchivePageSettings {

    @Value("${archive.bucket.name}")
    private String bucketName;

    @Value("${archive.page.size:50}")
    private int pageSize;

    public int pageSize() {
        return pageSize;
    }
}
